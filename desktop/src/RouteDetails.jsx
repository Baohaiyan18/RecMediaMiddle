import React, { useRef } from 'react'

export default function RouteDetails({name,children}){
  const dialog=useRef(null)
  return <>
    <button className="secondary" aria-haspopup="dialog" onClick={()=>dialog.current.showModal()}>
      Chi tiết {name}
    </button>
    <dialog ref={dialog} aria-label={name}>
      <h2>{name}</h2>
      {children}
      <button onClick={()=>dialog.current.close()}>Đóng</button>
    </dialog>
  </>
}
