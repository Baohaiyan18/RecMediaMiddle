// Logic thuần cho log giao diện, không phụ thuộc Tauri để chạy được unit test bằng Node.

// Mô tả lỗi bất kỳ (Error, chuỗi lỗi Rust trả về, object) thành một chuỗi dễ đọc.
export function describe(e){
  if(e instanceof Error)return `${e.name}: ${e.message}${e.stack?`\n${e.stack}`:''}`
  if(typeof e==='string')return e
  if(e==null)return String(e)
  try{return JSON.stringify(e)}catch{return String(e)}
}

// Gom lỗi lặp lại: cùng key và cùng nội dung trong quietMs chỉ ghi một lần,
// lần ghi kế tiếp kèm số lần đã bỏ qua. Trả về chuỗi cần ghi hoặc null.
export function createDeduper(quietMs=60_000){
  const recent=new Map()
  return function dedupe(key,message,now=Date.now()){
    const last=recent.get(key)
    if(last&&last.message===message&&now-last.at<quietMs){
      last.repeats++
      return null
    }
    const note=last?.repeats?` (lỗi trước lặp thêm ${last.repeats} lần)`:''
    recent.set(key,{message,at:now,repeats:0})
    return message+note
  }
}

// Lệnh đã được Rust ghi log chi tiết, không ghi lại ở giao diện.
export const LOGGED_IN_RUST=new Set(['panel_command','frontend_log'])
