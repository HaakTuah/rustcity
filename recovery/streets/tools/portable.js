// Compare every byte as it arrives. Never publish the sessions or the raw output.
'use strict'
const {spawn}=require('node:child_process')
const fs=require('node:fs')
const {createHash}=require('node:crypto')
const assert=require('node:assert/strict')
const {once}=require('node:events')
async function check(){
 const module=new WebAssembly.Module(fs.readFileSync('/tmp/check.wasm'))
 assert.equal(WebAssembly.Module.imports(module).length,0)
 const child=spawn('/tmp/check',[],{stdio:['ignore','pipe','inherit']})
 const finish=once(child,'exit')
 const stream=child.stdout[Symbol.asyncIterator]()
 let tail=Buffer.alloc(0),compared=0,frames=0
 async function read(count){
   const body=Buffer.allocUnsafe(count)
   let at=0
   while(at<count){
     if(tail.length===0){
        const next=await stream.next()
        if(next.done)throw new Error('Truncated native state')
        tail=next.value
     }
     const n=Math.min(tail.length,count-at)
     tail.copy(body,at,0,n);tail=tail.subarray(n);at+=n
   }
   return body
 }
 try{
    for(const [town,label] of ['island','valley','island-pr3'].entries()){
      for(const [scenario,plan] of ['reconsider','together','bike','pending','high-seed'].entries()){
        const w=new WebAssembly.Instance(module,{}).exports
        w.reset(town,scenario)
        const hash=createHash('sha256')
        for(let tick=0;tick<=96;tick++){
          const id=label+' '+plan+' '+tick
          const header=await read(4),n=header.readUInt32LE(0)
          assert(n>100000&&n<15000000,id)
          const native=await read(n)
          assert.equal(w.advance(),n,id+' length')
          const wasm=Buffer.from(w.memory.buffer,w.start(),n)
          if(!native.equals(wasm)){
             const i=native.findIndex((x,i)=>x!==wasm[i])
             throw new Error(id+' differs at '+i)
          }
          hash.update(header).update(native)
          compared+=n;frames++
        }
        console.log(label,plan,hash.digest('hex'))
      }
    }
    assert.equal(tail.length,0);assert((await stream.next()).done)
    assert.deepEqual(await finish,[0,null])
    console.log('Matched',frames,'frames,',compared,'bytes,',frames*500,'resident observations, 135 restores, 15 fresh Wasm instances.')
 }finally{if(child.exitCode===null)child.kill()}
}
check().catch(e=>{console.error(e);process.exitCode=1})
