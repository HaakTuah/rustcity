// Optional input surface for the existing Bevy client. No world state or simulated outcomes.
const get=id=>document.getElementById(id)
const surface=get('town'), splash=get('loading'), info=get('credits'), bar=get('bar')
// The client selects a UI target on a primary pointer press. Some fast
// touchscreen taps begin and end between two Bevy frames. Use one mouse
// press, after the cursor has reached the target. Never pass both paths.
let finger=null,clickPending=false
function point(name,e,button,buttons){
 // Some WebGL windows use a single pixel per CSS pixel even on HiDPI.
 // Winit multiplies event offsets by DPR. Use the actual drawing buffer.
 const rect=surface.getBoundingClientRect()
 const clientX=rect.left+(e.clientX-rect.left)*surface.width/(rect.width*devicePixelRatio)
 const clientY=rect.top+(e.clientY-rect.top)*surface.height/(rect.height*devicePixelRatio)
 const pointer=new PointerEvent(name,{pointerType:'mouse',pointerId:1,isPrimary:true,
   bubbles:true,cancelable:true,composed:true,clientX,clientY,
   button,buttons,view:window})
 // Winit iterates the coalesced samples when supported. Browsers normally
 // give a scripted move zero samples, leaving the previous hover target.
 if(name==='pointermove'&&pointer.getCoalescedEvents)
   Object.defineProperty(pointer,'getCoalescedEvents',{value:()=>[pointer]})
 surface.dispatchEvent(pointer)
}
function onGlass(e){
 if(e.pointerType!=='touch')return
 e.stopImmediatePropagation()
 if(e.cancelable)e.preventDefault()
 if(!e.isPrimary||e.type==='pointercancel'){finger=null;return}
 if(e.type==='pointerdown'){
   if(clickPending||info.open||!splash.hidden)return
   surface.focus({preventScroll:true})
   finger=e
   point('pointerenter',e,-1,0)
   point('pointermove',e,-1,0)
   return
 }
 if(!finger||finger.pointerId!==e.pointerId)return
 if(Math.hypot(finger.clientX-e.clientX,finger.clientY-e.clientY)>10){finger=null;return}
 if(e.type!=='pointerup')return
 const at=finger
 clickPending=true
 requestAnimationFrame(()=>requestAnimationFrame(()=>{
   clickPending=false
   if(finger!==at||document.hidden||info.open||document.activeElement!==surface)return
   finger=null
   point('pointerdown',at,0,1)
   requestAnimationFrame(()=>point('pointerup',at,0,0))
 }))
}
for(const name of ['pointerdown','pointermove','pointerup','pointercancel'])
 surface.addEventListener(name,onGlass,{capture:true,passive:false})
for(const name of ['blur','resize','pagehide'])window.addEventListener(name,()=>{finger=null})
get('keys').addEventListener('pointerdown',()=>{finger=null},true)
const touch=matchMedia('(pointer:coarse), (any-pointer:coarse), (max-width:1000px), (max-height:700px)')
const keyPads={
 explore:[
  ['Left','ArrowLeft',1],['Forward','KeyW',1],['Right','ArrowRight',1],
  ['Next view','KeyN'],['Back','KeyS',1],['Compare','KeyX'],
  ['Walk / cycle','KeyC'],['Tour','KeyZ'],['Notes','KeyF']],
 home:[
  ['Leave street','KeyO'],['People','KeyP'],['Enter','Enter'],
  ['Aim','KeyG'],['Pick roof','KeyR'],['History','KeyY'],
  ['Close','Escape'],['+15 min','Period'],['Play / pause','Space']],
 pairs:[
  ['Previous','ArrowLeft'],['Row up','ArrowUp'],['Next','ArrowRight'],
  ['Close','Escape'],['Row down','ArrowDown'],['Enter','Enter'],
  ['Show all','KeyA'],['+15 min','Period'],['Home keys','HomeKeys']],
 trip:[
  ['Jon leaves','KeyM'],['Jon returns','KeyY'],['Ada arrives','KeyJ'],
  ['−1 metre','BracketLeft'],['Door','KeyV'],['+1 metre','BracketRight'],
  ['Pause reel','Comma'],['Next view','KeyN'],['Labels','KeyI']],
 more:[
  ['Save','KeyV'],['Load','KeyL'],['Other town','KeyT'],
  ['Fly up','KeyE',1],['Fly down','KeyQ',1],['Menu','KeyK'],
  ['Help','Help'],['Full screen','Fullscreen'],['Hide controls','Hide']]
}
const guide={
 explore:'Hold to move. Try Tour, or use Homes to visit a household. Walk / cycle also switches to flight.',
 home:'At the church tap Leave street once, then Aim, Pick roof and Enter. Inside, tap the game buttons or use History.',
 pairs:'Tap a pair or move in steps of 1 or 25. Check the home number, then Enter. From flight pick the roof next.',
 trip:'Street study only. Replays advance the first paused day. Follow Jon from home, or see Ada get to work.',
 more:'Save and load in a home. For the street study switch to Explore. Rotate for a wider view.'
}
const activeKeys=new Set()
// The camera cancels a pending pick on window blur. Keep canvas focus when
// tapping the input pad, and allow a focus change to settle before a pick.
get('keys').addEventListener('mousedown',e=>e.preventDefault())
function type(code,down){
 const key=code.startsWith('Key')?code.slice(3).toLowerCase():({Space:' ',Period:'.',Comma:',',BracketLeft:'[',BracketRight:']'})[code]||code
 surface.focus({preventScroll:true})
 surface.dispatchEvent(new KeyboardEvent(down?'keydown':'keyup',{key,code,bubbles:true,cancelable:true,composed:true}))
}
function pressKey(code,button,keep=false){
 if(activeKeys.has(code)||info.open||!splash.hidden)return
 let item={code,button}
 activeKeys.add(code)
 button.classList.add('down')
 type(code,true)
 const release=()=>{
   if(!activeKeys.has(item.code))return
   activeKeys.delete(item.code)
   item.button.classList.remove('down')
   type(item.code,false)
   releasing.delete(release)
 }
 releasing.add(release)
 if(!keep) requestAnimationFrame(()=>requestAnimationFrame(release))
 return release
}
const releasing=new Set()
const clearKeys=()=>Array.from(releasing).forEach(f=>f())
addEventListener('blur',clearKeys)
document.addEventListener('visibilitychange',()=>{if(document.hidden)clearKeys()})
function panel(name){
 clearKeys()
 for(const opt of ['home','explore','trip','more'])get(opt).setAttribute('aria-pressed',String((name==='pairs'?'home':name)===opt))
 get('tip').textContent=guide[name]
 get('pad').replaceChildren()
 for(const [text,code,hold] of keyPads[name]){
   const b=document.createElement('button')
   b.type='button';b.textContent=text;b.dataset.code=code
   if(hold){
     b.className='hold'
     let end
     b.onpointerdown=e=>{
       if(end||e.button!==0)return
       b.setPointerCapture(e.pointerId)
       end=pressKey(code,b,true)
     }
     b.onlostpointercapture=b.onpointercancel=b.onpointerup=()=>{if(end)end();end=null}
     b.onclick=e=>{if(!e.detail)pressKey(code,b)}
   }else if(code==='HomeKeys')b.onclick=()=>panel('home')
   else if(code==='Help')b.onclick=()=>info.showModal()
   else if(code==='Hide')b.onclick=()=>controls(false)
   else if(code==='Fullscreen'){
      b.onclick=async()=>{
        try{if(document.fullscreenElement)await document.exitFullscreen()
        else await document.documentElement.requestFullscreen()}
        catch{get('tip').textContent='Full screen unavailable. Hide the controls to use more of this window.'}
      }
   }else b.onclick=()=>{
     if(code==='KeyR'){
       surface.focus({preventScroll:true})
       requestAnimationFrame(()=>requestAnimationFrame(()=>pressKey(code,b)))
     }else{
       pressKey(code,b)
       if(code==='KeyP'||name==='pairs'&&(code==='Enter'||code==='Escape')){
         const next=code==='KeyP'?'pairs':'home'
         requestAnimationFrame(()=>requestAnimationFrame(()=>{if(b.isConnected)panel(next)}))
       }
     }
   }
   get('pad').append(b)
 }
}
function controls(open){
 clearKeys()
 get('keys').hidden=!open
 get('tools').hidden=open||!touch.matches
}
for(const id of ['home','explore','trip','more'])get(id).onclick=()=>panel(id)
get('zoom').onclick=()=>{
 const view=get('view'),zoom=get('zoom'),big=view.classList.toggle('large')
 zoom.setAttribute('aria-pressed',String(big))
 zoom.setAttribute('aria-label',big?'Fit the game on screen':'Enlarge the game and scroll to read')
 zoom.textContent=big?'Fit':'Zoom'
 view.scrollTo((view.scrollWidth-view.clientWidth)/2,(view.scrollHeight-view.clientHeight)/2)
 get('tip').textContent=big?'Drag to read the game. Tap Fit to see the whole view.':'Full view. Tap Zoom to read small text.'
 surface.focus({preventScroll:true})
}
panel('explore')
get('info').onclick=()=>info.showModal()
get('again').onclick=()=>{
 if(location.hash==='#morning')history.replaceState(null,'',location.pathname+location.search)
 location.reload()
}
get('tools').onclick=()=>controls(true)
get('done').onclick=()=>info.close()
info.onclose=()=>{if(splash.hidden)surface.focus({preventScroll:true})}
document.addEventListener('keydown',e=>{
 if(e.code==='F1'){
    e.preventDefault()
    if(info.open)info.close();else info.showModal()
 }
 if(e.code==='F2'&&splash.hidden&&!info.open){e.preventDefault();controls(get('keys').hidden)}
})
// Three screenshots of the released game. A visitor can read the example
// even when WebGL is unavailable. No simulation or save access on this path.
const samples=[...get('picks').querySelectorAll('button')]
function selectSample(button){
 const content=get(button.dataset.shot+'-shot').content.cloneNode(true)
 const img=content.querySelector('img')
 const url=img.getAttribute('src')
 for(const sample of samples)sample.setAttribute('aria-pressed',String(sample===button))
 get('picture').href=url
 get('enlarge').href=url
 get('picture').replaceChildren(img)
 get('caption').replaceChildren(content)
}
for(const button of samples)button.onclick=()=>selectSample(button)
function example(title,description,retry){
 get('detail').textContent=title
 get('count').textContent=description
 get('again').textContent=retry?'Try again':'Play in 3D'
 get('done').textContent='Close'
 get('again').hidden=false
 splash.hidden=false
 splash.classList.add('example')
 get('lesson').hidden=false
 bar.hidden=true
 selectSample(samples[0])
}
let stopped=false,ready=false
const failed=error=>{
 const message=String(error?.message||error)
 if(stopped||message.includes('Using exceptions for control flow'))return
 stopped=true
 const gl=message.includes('WebGL 2')
 const unsupported=message.includes('Browser support')
 const network=/Game file|fetch|network/i.test(message)
 const title=ready?'The game stopped unexpectedly.':gl?'WebGL 2 is unavailable.':unsupported?'This browser needs an update.':
     network?'The game download was interrupted.':'The game could not finish loading.'
 const next=ready?'Retrying starts a new session. You can load your last save from the same browser.':
     gl?'Try your regular browser outside the app. Check that graphics acceleration is enabled.':
     unsupported?'Use an up-to-date browser with WebAssembly, gzip decompression and WebGL 2.':
     network?'Check your connection and try again.':'Close unused tabs and try again in a current browser with WebGL 2.'
 example(title,next,true)
}
window.addEventListener('error',e=>failed(e.message))
window.addEventListener('unhandledrejection',e=>failed(e.reason))
function arrived(){
 if(stopped)return
 ready=true
 splash.hidden=true
 if(!info.open)surface.focus({preventScroll:true})
 controls(touch.matches)
}
async function loadTown(){
 if(typeof WebAssembly!=='object'||typeof DecompressionStream!=='function')throw Error('Browser support')
 const checker=document.createElement('canvas'),gl=checker.getContext('webgl2')
 if(!gl)throw Error("WebGL 2 is unavailable.")
 gl.getExtension('WEBGL_lose_context')?.loseContext()
 const files=@@FILES@@
 const size=@@SIZE@@
 let loaded=0,cursor=0
 const parts=[]
 get('detail').textContent='Loading the game and both towns…'
 function progress(){
   bar.value=loaded*100/size
   get('count').textContent=(loaded/1048576).toFixed(1)+' of '+(size/1048576).toFixed(1)+' MiB'
 }
 progress()
 async function pull(){
    while(cursor<files.length){
      const i=cursor++,part=files[i]
      const response=await fetch(part[0],{credentials:'same-origin'})
      if(!response.ok)throw Error('Game file unavailable ('+response.status+').')
      const bytes=await response.arrayBuffer()
      if(stopped)return
      if(bytes.byteLength!==part[1])throw Error('Game file arrived incomplete.')
      parts[i]=bytes;loaded+=bytes.byteLength;progress()
    }
 }
 await Promise.all([pull(),pull()])
 get('detail').textContent='Starting Bevy…'
 const stream=new Blob(parts).stream().pipeThrough(new DecompressionStream("gzip"))
 parts.length=0
 const module=await new Response(stream).arrayBuffer()
 if(module.byteLength!==@@LENGTH@@)throw Error('Incomplete game build.')
 get('detail').textContent='Preparing the streets of Røst…'
 get('count').textContent='This can take a moment on the first visit.'
 await __wbg_init({module_or_path:module})
 arrived()
}
if(location.hash==='#morning'){
 stopped=true
 example('Meet Åse and Lars in home 23.','See one morning in three screenshots. Choose Play in 3D to start your own game.',false)
}else loadTown().catch(e=>String(e).includes('Using exceptions for control flow')?arrived():failed(e))
