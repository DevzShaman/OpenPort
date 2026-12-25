#[path = "../monitor.rs"]
mod monitor;
#[path = "../safety.rs"]
mod safety;
use serde_json::{Value, json};
use std::io::{self, BufRead};
use sysinfo::System;
const TOOLS: [&str; 8] = [
    "list_ports",
    "inspect_port",
    "find_free_port",
    "list_projects",
    "get_process_tree",
    "find_duplicates",
    "get_system_usage",
    "request_stop_process",
];
fn run(name: &str, a: &Value) -> Result<Value, String> {
    if name == "find_free_port" {
        let start = a
            .get("start")
            .unwrap_or(&json!(3000))
            .as_u64()
            .filter(|n| (1024..=65535).contains(n))
            .ok_or("Expected start 1024–65535")?;
        return (start..=65535)
            .find(|&n| {
                std::net::TcpListener::bind(("0.0.0.0", n as u16)).is_ok()
                    && std::net::TcpListener::bind(("::", n as u16)).is_ok()
            })
            .map(|n| json!({"port":n,"reserved":false}))
            .ok_or("No bindable port found".into());
    }
    let mut sys = System::new().map_err(|e| e.to_string())?;
    let mut rows = monitor::scan(&mut sys)?;
    match name {
        "list_ports" => {}
        "request_stop_process" => {
            let owners: Vec<_> = rows.iter().filter(|r| r["port"] == a["port"]).collect();
            if owners.len() != 1 {
                return Err("Select a unique endpoint in the dashboard".into());
            }
            let r = owners[0];
            return safety::request(
                r["pid"].as_u64().ok_or("Missing PID")? as u32,
                r["port"].as_u64().ok_or("Missing port")? as u16,
                r["token"].as_str().ok_or("Protected")?,
            )
            .map(Value::String);
        }
        "inspect_port" => {
            if !a["port"].as_u64().is_some_and(|n| (1..=65535).contains(&n)) {
                return Err("Invalid port".into());
            }
            rows.retain(|r| r["port"] == a["port"])
        }
        "get_process_tree" => {
            rows.retain(|r| r["pid"] == a["pid"]);
            if rows.is_empty() {
                return Err("No endpoint owner found".into());
            }
            return Ok(json!({"ancestors":rows[0]["tree"],"children":rows[0]["children"]}));
        }
        "list_projects" => {
            let projects: std::collections::BTreeSet<_> =
                rows.iter().filter_map(|r| r["project"].as_str()).collect();
            return Ok(json!(projects));
        }
        "find_duplicates" => rows.retain(|r| r["duplicate"] == true),
        "get_system_usage" => {
            return Ok(
                json!({"memory_bytes":sys.used_memory(),"total_bytes":sys.total_memory(),"endpoints":rows.len()}),
            );
        }
        _ => return Err("Unknown command".into()),
    }
    for row in &mut rows {
        for k in ["arguments", "exe", "children", "tree", "cpu"] {
            row.as_object_mut().unwrap().remove(k);
        }
    }
    Ok(json!(rows))
}
fn reply(m: Value) -> Option<Value> {
    let id = m.get("id")?;
    let p = &m["params"];
    let result = match m["method"].as_str()? {
        "initialize" => {
            json!({"protocolVersion":"2025-06-18","capabilities":{"tools":{}},"serverInfo":{"name":"OpenPort","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        "tools/list" => json!({"tools":TOOLS.iter().map(|n|{
 let (key,max)=match *n{"inspect_port"|"request_stop_process"=>("port",65535u64),"get_process_tree"=>("pid",u32::MAX as u64),"find_free_port"=>("start",65535),_=>("",0)};
 let schema=if key.is_empty(){json!({"type":"object","properties":{}})}else{json!({"type":"object","properties":{(key):{"type":"integer","minimum":if key=="start"{1024}else{1},"maximum":max}},"required":if key=="start"{vec![]}else{vec![key]}})};
 json!({"name":n,"description":n.replace('_'," "),"inputSchema":schema,"annotations":{"readOnlyHint":*n!="request_stop_process","destructiveHint":*n=="request_stop_process"}})
 }).collect::<Vec<_>>()}),
        "tools/call" => match run(p["name"].as_str().unwrap_or_default(), &p["arguments"]) {
            Ok(v) => json!({"content":[{"type":"text","text":v.to_string()}]}),
            Err(e) => json!({"isError":true,"content":[{"type":"text","text":e}]}),
        },
        _ => {
            return Some(
                json!({"jsonrpc":"2.0","id":id,"error":{"code":-32601,"message":"Unknown method"}}),
            );
        }
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
fn main() {
    let mut args = std::env::args().skip(1);
    let cmd = args.next().unwrap_or_default();
    if cmd == "mcp" {
        for line in io::stdin().lock().lines().map_while(Result::ok) {
            match serde_json::from_str(&line) {
                Ok(m) => {
                    if let Some(r) = reply(m) {
                        println!("{r}")
                    }
                }
                Err(_) => println!(
                    "{}",
                    json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}})
                ),
            }
        }
        return;
    }
    let mut a = json!({});
    let name = match cmd.as_str() {
        "--version" => {
            println!("OpenPort {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        "list" => "list_ports",
        "inspect" | "stop" => {
            a["port"] = json!(args.next().and_then(|s| s.parse::<u16>().ok()));
            if cmd == "stop" {
                "request_stop_process"
            } else {
                "inspect_port"
            }
        }
        "find-free" => {
            if let Some(v) = args.next() {
                a["start"] = json!(v.parse::<u16>().ok())
            }
            "find_free_port"
        }
        "projects" => "list_projects",
        "duplicates" => "find_duplicates",
        "doctor" => "get_system_usage",
        _ => {
            eprintln!(
                "openport-cli list | inspect PORT | stop PORT | find-free [START] | projects | duplicates | doctor | mcp | --version"
            );
            std::process::exit(2)
        }
    };
    match run(name, &a) {
        Ok(v) => println!("{v}"),
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1)
        }
    }
}
#[test]
fn rpc() {
    assert!(reply(json!({"method":"notifications/initialized"})).is_none());
    assert_eq!(
        reply(json!({"id":1,"method":"tools/list"})).unwrap()["result"]["tools"]
            .as_array()
            .unwrap()
            .len(),
        8
    );
    assert!(run("find_free_port", &json!({"start":0})).is_err());
}
