import {chromium} from 'playwright-core';
import {createServer} from 'node:http';
import {mkdirSync,writeFileSync} from 'node:fs';
import assert from 'node:assert/strict';
import sharp from 'sharp';
import gif from 'gifenc';
const {GIFEncoder, quantize, applyPalette}=gif;
const server=createServer((req,res)=>res.end('OpenPort test'));
await new Promise((resolve,reject)=>server.once('error',reject).listen(0,'127.0.0.1',resolve));
const port=String(server.address().port);
const browser=await chromium.connectOverCDP('http://127.0.0.1:'+(process.env.OPENPORT_TEST_PORT||9333),{timeout:20000});
const page=browser.contexts()[0].pages()[0];
page.setDefaultTimeout(20000);
await page.setViewportSize({width:1480,height:830});
const click=async name=>page.getByRole('button',{name,exact:true}).first().click();
const search=page.getByLabel('Search',{exact:true});
mkdirSync('captures',{recursive:true});
const encoder=GIFEncoder();
async function capture(name){
 await page.waitForTimeout(450);
 const png=await page.screenshot({path:'captures/'+name+'.png'});
 const raw=await sharp(png).resize(976).ensureAlpha().raw().toBuffer({resolveWithObject:true});
 const palette=quantize(raw.data,256);
 encoder.writeFrame(applyPalette(raw.data,palette),raw.info.width,raw.info.height,{palette,delay:1800});
}
try {
 await click('Settings'); await page.locator('main select').first().selectOption('Light'); await click('Overview'); await click('Refresh');
 await search.fill(port);
 await page.locator('tbody tr').filter({hasText:'node.exe'}).first().waitFor();
 await click('Pause');
 await click('Resume'); await page.mouse.move(0,0); await capture('overview');
 await click('Ports');
 await search.fill(port);
 await page.locator('main select').selectOption('TCP');
 assert.ok(await page.locator('tbody tr').count()>0);
 await page.getByPlaceholder('Desired port').fill(port);
 await click('Check TCP');
 await page.getByText(/Bindable TCP ports/).waitFor();
 assert.ok(!(await page.getByText(/Bindable TCP ports/).innerText()).split('Bindable TCP ports: ')[1].split(' ·')[0].split(', ').includes(port)); await page.mouse.move(0,0); await capture('ports');
 await page.locator('main select').selectOption('UDP');
 await page.getByText(/No matching endpoints/).waitFor();
 for(const nav of ['Processes','Projects','AI Agents','History']){
  await click(nav);await search.fill(port);
  await page.getByRole('heading',{name:nav,exact:true}).waitFor();
  if(nav==='Processes')await capture('processes');
 }
 await click('Settings');
 await page.locator('main select').first().selectOption('Light');
 await capture('settings');
 await page.reload();
 await click('Settings');
 assert.equal(await page.locator('main select').first().inputValue(),'Light');
 await page.locator('main select').first().selectOption('Dark');
 encoder.finish();
 writeFileSync('captures/demo.gif',encoder.bytes());
 console.log('Live TCP, search, filters, pause, port alternatives and settings persistence passed');
}finally{server.close();await browser.close()}
