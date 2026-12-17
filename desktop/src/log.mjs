// Ghi log giao diện vào cùng file log của Rust (lệnh frontend_log, Rust che mật khẩu/token).
// Dùng `invoke` từ module này thay cho '@tauri-apps/api/core' để lỗi lệnh được ghi lại.
import {invoke as tauriInvoke} from '@tauri-apps/api/core'
import {describe,createDeduper,LOGGED_IN_RUST} from './log-core.mjs'

const dedupe=createDeduper()

function send(level,message){
  return tauriInvoke('frontend_log',{level,message:String(message)})
    .catch(e=>console.error('Không ghi được log',e))
}

export const log={
  error:m=>send('error',m),
  warn:m=>send('warn',m),
  info:m=>send('info',m),
  debug:m=>send('debug',m),
}

// Ghi lỗi một lần cho mỗi nội dung lặp lại trong 60 giây.
export function report(key,level,error){
  const message=dedupe(key,describe(error))
  if(message)send(level,message)
}

// Không ghi tham số lệnh: có thể chứa user/password.
export async function invoke(cmd,args,options){
  try{
    return await tauriInvoke(cmd,args,options)
  }catch(e){
    if(!LOGGED_IN_RUST.has(cmd))report('invoke:'+cmd,'warn',`invoke ${cmd} thất bại: ${describe(e)}`)
    throw e
  }
}

export function installGlobalHandlers(label){
  window.addEventListener('error',e=>{
    const where=e.filename?` tại ${e.filename}:${e.lineno}:${e.colno}`:''
    report('window.error','error',`Lỗi JavaScript${where}: ${describe(e.error??e.message)}`)
  })
  window.addEventListener('unhandledrejection',e=>{
    report('unhandledrejection','error',`Promise bị từ chối không xử lý: ${describe(e.reason)}`)
  })
  log.info(`Giao diện ${label} đã tải · ${navigator.userAgent}`)
}
