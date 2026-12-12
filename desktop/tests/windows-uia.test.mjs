import test from 'node:test'
import assert from 'node:assert/strict'
import { execFileSync } from 'node:child_process'
import { openDesktop } from './desktop-session.mjs'

test('UI-05 Windows UI Automation exposes panel, preset and Stop buttons',async t=>{
  const {page,child}=await openDesktop(t)
  for(const name of ['Multi View · 9','Gán VISCA vào CAM 1','Gán Canon XC vào CAM 1']){
    await page.getByRole('button',{name,exact:true}).click()
  }
  await page.getByLabel('Thứ tự preset').fill('1,2,1')
  await page.getByLabel('Đích 2').press('Space')
  await page.getByRole('button',{name:'Xem trước',exact:true}).press('Enter')
  await page.getByRole('button',{name:'Chỉnh lựa chọn'}).waitFor()
  for(const deck of ['HyperDeck A','HyperDeck B']){
    await page.getByLabel('Đầy '+deck).press('Space')
    await page.getByRole('button',{name:'Xem hàng lỗi · '+deck}).waitFor()
  }
  await page.getByRole('button',{name:'Stop Canon XC CAM 1'}).focus()
  const readNames=type=>JSON.parse(execFileSync('pwsh',['-NoProfile','-Command',`
    $ErrorActionPreference='Stop'
    [Console]::OutputEncoding=[System.Text.Encoding]::UTF8
    Add-Type -AssemblyName UIAutomationClient
    $handle=(Get-Process -Id ${child.pid}).MainWindowHandle
    $window=[System.Windows.Automation.AutomationElement]::FromHandle($handle)
    $condition=[System.Windows.Automation.PropertyCondition]::new(
      [System.Windows.Automation.AutomationElement]::ControlTypeProperty,
      [System.Windows.Automation.ControlType]::${type})
    for($i=0; $i -lt 20; $i++){
      $items=$window.FindAll([System.Windows.Automation.TreeScope]::Descendants,$condition)
      if($items.Count -gt 0){break}
      Start-Sleep -Milliseconds 200
    }
    ConvertTo-Json -Compress -InputObject @($items | ForEach-Object { $_.Current.Name })
  `],{encoding:'utf8',timeout:20000,windowsHide:true}))
  const names=readNames('Button')
  t.diagnostic(names.length+' Windows UIA buttons')
  assert.ok(names.every(name=>name.trim()))
  const checks=readNames('CheckBox')
  for(const name of ['UI → ATEM Master','ATEM Master → nhóm']) assert.ok(checks.includes(name),name)
  for(const name of ['VISCA pan -50','Canon XC focus 50','Stop VISCA CAM 1','Stop Canon XC CAM 1',
    'Lên bước 2','Xuống bước 1','Chỉnh lựa chọn','Xem hàng lỗi · HyperDeck A',
    'Xem hàng lỗi · HyperDeck B','Stop nhóm từ UI','Stop nhóm từ Master',
    'Stop CAM 1','Stop cue CAM 1',...Array.from({length:9},(_,i)=>'Gọi preset 1 trên CAM '+(i+1))]){
    assert.ok(names.includes(name),name)
  }
  for(const panel of ['VISCA','Canon XC']){
    await page.getByRole('button',{name:'Ngắt '+panel}).press('Enter')
    await page.getByText(panel+' · Đã ngắt · CAM 1').waitFor()
  }
  const messages=readNames('Text')
  for(const panel of ['VISCA','Canon XC']) assert.ok(messages.includes(panel+' · Đã ngắt · CAM 1'))
  assert.equal(messages.filter(text=>text==='Media đầy').length,2)
  const slots=page.getByLabel('Thứ tự preset')
  await slots.fill('1,9')
  await page.getByRole('button',{name:'Lưu cue',exact:true}).focus()
  assert.match(readNames('Text').join(''),/CAM 1 · bank 1 · Thứ tự preset cần 1–64 bước, mỗi slot là số nguyên 1–8/)
  await slots.fill('1,1')
  await page.getByLabel('Giữ (s)').fill('60')
  for(const name of ['Lưu slot 1','Lưu cue','Start cue']){
    await page.getByRole('button',{name,exact:true}).click()
  }
  await page.getByText(/CAM 1 · sequence · bank 1/).waitFor()
  assert.match(readNames('Text').join(''),/CAM 1 · sequence · bank 1 · bước 1\/2 · slot 1/)
  await page.getByRole('button',{name:'Stop cue CAM 1'}).press('Enter')
})
