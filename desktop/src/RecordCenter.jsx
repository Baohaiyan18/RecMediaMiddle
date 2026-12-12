import React from 'react'

export default function RecordCenter({studio,act}){
 const {recorders:r,lab,cameras}=studio
 const {ui_to_master,master_to_group,armed}=lab.settings
 const decks=armed.filter(serial=>serial!=='ATEM Master')
 const targets=['ATEM Master',...decks]
 const separate=master_to_group&&!ui_to_master
 const preview=list=>list.length?'Start nhóm · '+list.length+' đích · '+list.join(', '):'Chưa chọn đích ghi · Arm thiết bị hoặc bật UI → ATEM Master'
 const rows=['ATEM Master','ATEM Aux','HyperDeck A','HyperDeck B',...cameras.map(c=>c.serial)].map(serial=>{
   const cam=cameras.find(c=>c.serial===serial)
   const online=cam?.online??(serial!=='ATEM Master'||lab.switcher)
   return {serial,cam,online,...r.devices[serial]}
 })
 return <fieldset id="recording" tabIndex={-1}><legend>Record Center · mô phỏng</legend>
 <label><input type="checkbox" checked={ui_to_master} onChange={e=>act('record_sync',{from_master:false,on:e.target.checked})}/>UI → ATEM Master</label>
 <label><input type="checkbox" checked={master_to_group} onChange={e=>act('record_sync',{from_master:true,on:e.target.checked})}/>ATEM Master → nhóm</label>
 {!master_to_group&&<span role="status">Đồng bộ từ Master đang tắt · dùng nút nhóm từ UI hoặc ghi riêng</span>}
 {['UI','Master'].map((source,i)=><React.Fragment key={source}>
 <button disabled={!!r.members.length || (i?!master_to_group:!ui_to_master&&!decks.length)}
   aria-describedby={!r.members.length?(i&&separate?'master-preview':'recording-preview'):undefined}
   onBlur={e=>{if(e.currentTarget.disabled) e.currentTarget.nextElementSibling.focus()}}
   onClick={()=>act('group',{master:!!i,on:true})}>Start nhóm từ {source}</button>
 <button disabled={!r.members.length || !!i&&!master_to_group} aria-describedby={r.members.length?'recording-scope':undefined}
   onBlur={e=>{if(e.currentTarget.disabled){
     const start=e.currentTarget.previousElementSibling
     if(start.disabled) document.getElementById('recording-preview')?.focus()
     else start.focus()
   }}}
   onClick={()=>act('group',{master:!!i,on:false})}>Stop nhóm từ {source}</button>
 </React.Fragment>)}
 {!r.members.length&&<>
   <p>{separate&&'UI · '}<span id="recording-preview" tabIndex={-1}>{preview(ui_to_master?targets:decks)}</span></p>
   {separate&&<p>Master · <span id="master-preview">{preview(targets)}</span></p>}
 </>}
 <p>#{r.operation} · {r.master?'Master':'UI'} · {rows.filter(d=>d.online&&d.recording).length} REC · {rows.filter(d=>d.unknown||!d.online).length} chưa xác nhận · {rows.filter(d=>d.error).length} lỗi</p>
 {rows.filter(d=>d.error).map(({serial})=>
 <button key={serial} onClick={()=>document.getElementById('recorder-'+encodeURIComponent(serial)).focus()}>Xem hàng lỗi · {serial}</button>)}
 {r.members.length>0&&<p id="recording-scope">Stop nhóm áp dụng cho {r.members.join(', ')}</p>}
 {rows.map(({serial,cam,online,recording,unknown,error,full=false,remaining_secs:remaining=3600,drop_reply=false})=>
 <div className="recorder" id={'recorder-'+encodeURIComponent(serial)} tabIndex={-1} role="group" aria-label={serial}
   aria-describedby={'status-'+encodeURIComponent(serial)} key={serial}>
 <strong>{cam?'CAM '+cam.id+' · ':''}{serial}</strong>
 {serial!=='ATEM Master'&&<label><input type="checkbox" checked={lab.settings.armed.includes(serial)} onChange={e=>act('arm',{serial,on:e.target.checked})}/>Arm {serial}</label>}
 <span>{cam?'Slot A':serial.startsWith('ATEM')?'Disk 1':'Bay 1'} · {online&&!unknown?new Date(remaining*1000).toISOString().slice(11,19):'--:--:--'}</span>
 <span id={'status-'+encodeURIComponent(serial)} role="status" aria-atomic="true"><span className="sr-only">{serial} · </span>{r.members.includes(serial)&&'Nhóm · '}{!online||unknown?'Chưa xác nhận':recording?'● REC':'Idle'} {error}</span>
 <label><input type="checkbox" checked={full} onChange={()=>act('media',{serial,full:!full,drop_reply})}/>Đầy {serial}</label>
 <label><input type="checkbox" checked={drop_reply} onChange={()=>act('media',{serial,full,drop_reply:!drop_reply})}/>Mất phản hồi {serial}</label>
 {unknown?<button disabled={!online} onClick={()=>act('query',{serial})}>Đọc lại {serial}</button>:
 <button disabled={!online} onClick={()=>act('transport',{serial,on:!recording})}>{recording?'Stop':'Start'} {serial}</button>}
 </div>)}
 </fieldset>
}
