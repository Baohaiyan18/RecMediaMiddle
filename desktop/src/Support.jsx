import React, { useEffect, useState } from 'react'
import { invoke } from './log.mjs'

// Gói chẩn đoán: khách bấm xuất rồi gửi file .zip cho bộ phận kỹ thuật.
export default function Support() {
  const [info, setInfo] = useState(null)
  const [busy, setBusy] = useState(false)
  const [saved, setSaved] = useState('')
  const [error, setError] = useState('')
  const [parts, setParts] = useState(null)
  useEffect(() => { invoke('support_info').then(setInfo).catch(e => setError(String(e))) }, [])
  const recheck = () => { setParts(null); invoke('runtime_check').then(setParts).catch(e => setError(String(e))) }
  useEffect(recheck, [])
  const broken = parts?.filter(c => c.required && !c.ok) ?? []
  const run = (cmd, args) => invoke(cmd, args).catch(e => { setError(String(e)) })
  async function exportBundle() {
    setBusy(true); setError(''); setSaved('')
    try { setSaved(await invoke('export_diagnostics')) }
    catch (e) { setError(String(e)) }
    finally { setBusy(false) }
  }
  return <section id="support" tabIndex={-1}><h2>Hỗ trợ</h2>
    <p>Khi gặp lỗi, bấm <b>Xuất gói chẩn đoán</b> và gửi file .zip cho bộ phận kỹ thuật. Gói gồm log, báo cáo crash, thông tin máy và cấu hình; mật khẩu và token đã được che.</p>
    {info && <p><small>Phiên bản {info.version} · build {info.build}<br/>Log: {info.log_dir}</small></p>}
    <div className="card actions">
      <button className="primary" disabled={busy} onClick={exportBundle}>{busy ? 'Đang xuất…' : 'Xuất gói chẩn đoán'}</button>
      <button className="secondary" onClick={() => { setError(''); run('open_log_folder') }}>Mở thư mục log</button>
    </div>
    <h3>Thành phần</h3>
    {broken.length > 0 && <p role="alert">Bộ cài thiếu {broken.map(c => c.name).join(', ')}. Cài lại Middle Control.</p>}
    {!parts ? <p><small>Đang kiểm tra…</small></p> : <ul className="components" aria-label="Thành phần">
      {parts.map(c => <li key={c.name}><b>{c.name}</b> · {c.ok ? 'Sẵn sàng' : 'Thiếu'} · {c.purpose}{c.required && ' · đóng gói'}
        {(c.path || c.detail) && <small>{[c.path, c.detail].filter(Boolean).join(' · ')}</small>}</li>)}
    </ul>}
    <button className="secondary" disabled={!parts} onClick={recheck}>Kiểm tra lại</button>
    {busy && <small role="status">Đang gom log và thông tin máy…</small>}
    {saved && <p role="status">Đã lưu <b>{saved}</b>{' '}
      <button className="secondary" onClick={() => { setError(''); run('reveal_export', { path: saved }) }}>Mở vị trí file</button></p>}
    {error && <p role="alert">{error}</p>}
  </section>
}
