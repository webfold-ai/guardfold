// Actual standalone Workerd HTTP entrypoint test, no preview data restrictions.
import assert from "node:assert/strict";
import {spawn} from "node:child_process";
import {createServer} from "node:net";
import {randomBytes} from "node:crypto";
import {mkdtemp,writeFile,rm} from "node:fs/promises";
import {tmpdir} from "node:os";
import {resolve} from "node:path";
const dir=import.meta.dirname,state=await mkdtemp(resolve(tmpdir(),"guardfold-api-test-"));
const token=randomBytes(32).toString("hex"),file=resolve(state,"token");await writeFile(file,token,{mode:0o600});
const socket=createServer();await new Promise((r,j)=>socket.listen(0,"127.0.0.1",r).once("error",j));
const port=socket.address().port;await new Promise(r=>socket.close(r));
const origin="http://127.0.0.1:"+port;
const child=spawn("sh",[resolve(dir,"run-local.sh")],{cwd:dir,env:{...process.env,GUARDFOLD_API_TOKEN_FILE:file,GUARDFOLD_LISTEN:"127.0.0.1:"+port},stdio:["ignore","pipe","pipe"],detached:true});
let diagnostics="";child.stderr.on("data",b=>diagnostics+=b.toString());child.stdout.on("data",b=>diagnostics+=b.toString());
async function stop(p){
 if(p.exitCode===null&&p.signalCode===null){
   await new Promise(resolve=>{
     const timer=setTimeout(()=>{try{process.kill(-p.pid,"SIGKILL")}catch{}resolve()},3000);
     p.once("exit",()=>{clearTimeout(timer);resolve()});
     try{process.kill(-p.pid,"SIGTERM")}catch{clearTimeout(timer);resolve()}
   });
 }
 p.stdout.destroy();p.stderr.destroy();
}
let passed=0;const status=async(p,n)=>{const r=await p;assert.equal(r.status,n,await r.clone().text());passed++;return r};
const post=(path,input,auth=token,extra={})=>fetch(origin+path,{method:"POST",headers:{"content-type":"application/json",...(auth?{authorization:"Bearer "+auth}:{}),...extra},body:typeof input==="string"?input:JSON.stringify(input)});
try{
 let ready=false;for(let i=0;i<80&&!ready;i++){if(child.exitCode!==null)throw Error(diagnostics);try{ready=(await fetch(origin+"/health",{signal:AbortSignal.timeout(200)})).ok}catch{}if(!ready)await new Promise(r=>setTimeout(r,100))}
 assert.ok(ready,diagnostics);
 assert.deepEqual(await(await status(fetch(origin+"/health"),200)).json(),{ok:true,service:"guardfold-api",version:1});
 assert.equal((await(await status(fetch(origin+"/contract.json"),200)).json()).hosted_webfold_auth,false);
 const w=Array(10).fill("read sales report");
 const input={witnesses:w,candidate:"read sales report"};
 await status(post("/v1/advisory",input,null),401);
 await status(post("/v1/advisory",input,"incorrect"),401);
 await status(post("/v1/advisory",input,"a".repeat(1024)),401);
 await status(post("/v1/advisory",input,token+", Bearer "+token),401);
 const a=await(await status(post("/v1/advisory",input),200)).json();
 assert.equal(a.decision,"lexical_candidate");assert.equal(a.witness_count,10);assert.equal(a.threshold,0);
 assert.equal(a.authorized,false);assert.equal(a.executed,false);assert.equal(a.coverage_claim,false);assert.equal(a.retained,false);
 const other=Array(10).fill("calibrate plant sensor");
 const b=await(await status(post("/v1/advisory",{witnesses:other,candidate:"read sales report"}),200)).json();
 assert.equal(b.decision,"abstain");assert.equal(b.authorized,false);
 const c=await(await status(post("/v1/advisory",{witnesses:other,candidate:"calibrate plant sensor"}),200)).json();
 assert.equal(c.decision,"lexical_candidate");
 await status(post("/v1/advisory",{witnesses:w,candidate:"!!!"}),400);
 await status(post("/v1/advisory",{witnesses:w,candidate:"a".repeat(513)}),400);
 await status(post("/v1/advisory",{witnesses:Array(65).fill("x"),candidate:"x"}),400);
 await status(post("/v1/advisory",{witnesses:w,candidate:"x",alpha_milli:0}),400);
 await status(post("/v1/advisory",{witnesses:["a","a"],candidate:"a"}),422);
 await status(post("/v1/advisory",{witnesses:Array.from({length:10},(_,i)=>"unique"+i),candidate:"a"}),422);
 await status(post("/v1/advisory",{...input,action:"delete"}),400);
 await status(post("/v1/advisory",'{"witnesses":["a"],"candidate":"a","candidate":"b"}'),400);
 await status(post("/v1/advisory","x".repeat(64*1024+1)),413);
 await status(post("/v1/advisory",input,token,{origin:"https://not-your-origin.example"}),403);
 await status(post("/v1/advisory?x=1",input),404);
 await status(fetch(origin+"/v1/advisory"),404);
 // A weak configured token must leave the actual service unavailable, not
 // open or issue an authorization. Relaunch the same self-host entrypoint.
 await stop(child);await writeFile(file,"a".repeat(64),{mode:0o600});
 const weak=spawn("sh",[resolve(dir,"run-local.sh")],{cwd:dir,env:{...process.env,GUARDFOLD_API_TOKEN_FILE:file,GUARDFOLD_LISTEN:"127.0.0.1:"+port},stdio:["ignore","pipe","pipe"],detached:true});
 weak.stderr.resume();weak.stdout.resume();
 try{
   let available=false;for(let i=0;i<80&&!available;i++){if(weak.exitCode!==null)break;try{available=(await fetch(origin+"/health",{signal:AbortSignal.timeout(200)})).status===503}catch{}if(!available)await new Promise(r=>setTimeout(r,100))}
   assert.ok(available,"weak secret must fail closed");
   await status(fetch(origin+"/health"),503);
   await status(post("/v1/advisory",{witnesses:Array(10).fill("x"),candidate:"x"},"a".repeat(64)),503);
 }finally{await stop(weak)}
 assert.ok(!diagnostics.includes(token),"token must not appear in process output");
 console.log("PASS",passed,"actual Workerd HTTP API assertions (caller data, Rust Guardfold, operator bearer, no external services)");
}finally{
 await stop(child);await rm(state,{recursive:true,force:true});
}
