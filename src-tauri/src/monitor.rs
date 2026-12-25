use netstat2::*;
use serde_json::{Value, json};
use std::path::Path;
use sysinfo::{Pid, System};

fn classify(s: &str) -> Option<&'static str> {
    [
        "sveltekit",
        "next",
        "vite",
        "angular",
        "nuxt",
        "astro",
        "nestjs",
        "express",
        "vue",
        "react",
        "flask",
        "django",
        "fastapi",
        "uvicorn",
        "ollama",
        "python",
        "node",
        "cargo",
        "rustc",
        "go",
    ]
    .into_iter()
    .find(|x| {
        s.split(|c: char| !c.is_ascii_alphanumeric())
            .any(|word| word == *x)
    })
}
pub fn scan(sys: &mut System) -> Result<Vec<Value>, String> {
    sys.refresh_all();
    let sockets = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP | ProtocolFlags::UDP,
    )
    .map_err(|e| e.to_string())?;
    let mut rows = vec![];
    for socket in sockets {
        let (proto, addr, port, state) = match socket.protocol_socket_info {
            ProtocolSocketInfo::Tcp(t) if t.state == TcpState::Listen => {
                ("TCP", t.local_addr, t.local_port, "Listening")
            }
            ProtocolSocketInfo::Tcp(t)
                if t.state == TcpState::Unknown
                    && t.remote_port == 0
                    && t.remote_addr.is_unspecified() =>
            {
                (
                    "TCP",
                    t.local_addr,
                    t.local_port,
                    "Unknown · local endpoint",
                )
            }
            ProtocolSocketInfo::Udp(u) => ("UDP", u.local_addr, u.local_port, "Bound"),
            _ => continue,
        };
        for pid in if socket.associated_pids.is_empty() {
            vec![0]
        } else {
            socket.associated_pids
        } {
            let p = sys.process(Pid::from_u32(pid));
            let mut tree = vec![];
            let mut current = p;
            let mut agent = None;
            let mut framework = None;
            let mut project = None;
            while let Some(q) = current {
                if tree.len() >= 16 {
                    break;
                }
                let name = q.name().to_string_lossy().to_lowercase();
                tree.push(json!([q.pid().as_u32(), name]));
                if agent.is_none()
                    && [
                        "codex.exe",
                        "claude.exe",
                        "opencode.exe",
                        "cursor.exe",
                        "windsurf.exe",
                        "code.exe",
                        "copilot.exe",
                    ]
                    .contains(&name.as_str())
                {
                    agent = Some(name.clone())
                }
                if tree.len() == 1 {
                    framework = classify(&name);
                    for a in q.cmd().iter().skip(1) {
                        let path = Path::new(a);
                        if path.is_absolute()
                            && path.to_string_lossy().as_bytes().get(1) == Some(&b':')
                        {
                            framework =
                                classify(&path.to_string_lossy().to_lowercase()).or(framework);
                            if project.is_none() {
                                project = path
                                    .ancestors()
                                    .skip(1)
                                    .find(|d| {
                                        !d.to_string_lossy().contains("node_modules")
                                            && [
                                                "package.json",
                                                "Cargo.toml",
                                                "go.mod",
                                                "pyproject.toml",
                                                "requirements.txt",
                                                ".git",
                                            ]
                                            .iter()
                                            .any(|f| d.join(f).exists())
                                    })
                                    .map(|d| d.to_path_buf());
                            }
                        }
                    }
                }
                current = q
                    .parent()
                    .and_then(|id| sys.process(id))
                    .filter(|parent| parent.start_time() <= q.start_time());
            }
            let children: Vec<_> = sys
                .processes()
                .values()
                .filter(|c| pid != 0 && c.parent() == Some(Pid::from_u32(pid)))
                .map(|c| json!([c.pid().as_u32(), c.name().to_string_lossy()]))
                .collect();
            rows.push(json!({"token":crate::safety::identity(pid),"state":state,"pid":pid,"port":port,"address":addr,"protocol":proto,"name":p.map(|q|q.name().to_string_lossy()),"exe":p.and_then(|q|q.exe()),"started":p.map(|q|q.start_time()),"uptime":p.map(|q|q.run_time()),"ram":p.map(|q|q.memory()),"cpu":p.map(|q|q.cpu_usage()),"framework":framework,"project":project,"agent":agent,"tree":tree,"children":children,"arguments":p.and_then(|q|q.cmd().len().checked_sub(1))}));
        }
    }
    for i in 0..rows.len() {
        let dup = !rows[i]["project"].is_null()
            && !rows[i]["framework"].is_null()
            && rows.iter().any(|r| {
                r["project"] == rows[i]["project"]
                    && r["framework"] == rows[i]["framework"]
                    && r["pid"] != rows[i]["pid"]
                    && r["port"] != rows[i]["port"]
            });
        rows[i]["duplicate"] = json!(dup);
    }
    Ok(rows)
}
#[test]
fn detection() {
    assert_eq!(classify("node_modules/vite/bin"), Some("vite"));
    assert_eq!(classify("explorer.exe"), None);
}
#[test]
fn live_endpoints() {
    for addr in ["127.0.0.1", "::1"] {
        let tcp = std::net::TcpListener::bind((addr, 0)).unwrap();
        let udp = std::net::UdpSocket::bind((addr, 0)).unwrap();
        let rows = scan(&mut System::new().expect("Windows process access")).unwrap();
        for (proto, port) in [
            ("TCP", tcp.local_addr().unwrap().port()),
            ("UDP", udp.local_addr().unwrap().port()),
        ] {
            assert!(rows.iter().any(|r| r["pid"] == std::process::id()
                && r["address"] == addr
                && r["port"] == port
                && r["protocol"] == proto));
        }
    }
}
pub fn free(start: u16) -> Result<Vec<u16>, String> {
    let busy: std::collections::HashSet<_> = get_sockets_info(
        AddressFamilyFlags::IPV4 | AddressFamilyFlags::IPV6,
        ProtocolFlags::TCP,
    )
    .map_err(|e| e.to_string())?
    .into_iter()
    .filter_map(|s| match s.protocol_socket_info {
        ProtocolSocketInfo::Tcp(t) => Some(t.local_port),
        _ => None,
    })
    .collect();
    Ok((start.max(1024)..=65535)
        .filter(|n| {
            !busy.contains(n)
                && ["127.0.0.1", "::1", "0.0.0.0", "::"]
                    .iter()
                    .all(|addr| std::net::TcpListener::bind((*addr, *n)).is_ok())
        })
        .take(3)
        .collect())
}
#[test]
fn excludes_loopback() {
    let listener = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
    let port = listener.local_addr().unwrap().port();
    assert!(!free(port).unwrap().contains(&port));
}
