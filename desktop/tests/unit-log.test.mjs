import test from 'node:test'
import assert from 'node:assert/strict'
import {describe,createDeduper,LOGGED_IN_RUST} from '../src/log-core.mjs'

test('describe turns any thrown value into readable text',()=>{
  const e=new TypeError('x is undefined')
  assert.match(describe(e),/^TypeError: x is undefined\n/)
  assert.equal(describe('Thiết bị đang xử lý lệnh khác.'),'Thiết bị đang xử lý lệnh khác.')
  assert.equal(describe({code:7}),'{"code":7}')
  assert.equal(describe(undefined),'undefined')
  const loop={};loop.self=loop
  assert.equal(describe(loop),'[object Object]')
})

test('repeated errors are written once per quiet window with a repeat count',()=>{
  const dedupe=createDeduper(1000)
  assert.equal(dedupe('invoke:video_frame','timeout',0),'timeout')
  assert.equal(dedupe('invoke:video_frame','timeout',100),null)
  assert.equal(dedupe('invoke:video_frame','timeout',200),null)
  assert.equal(dedupe('invoke:rtsp_frame','timeout',300),'timeout','keys are independent')
  assert.equal(dedupe('invoke:video_frame','refused',400),'refused (lỗi trước lặp thêm 2 lần)')
  assert.equal(dedupe('invoke:video_frame','refused',1500),'refused','quiet window elapsed')
})

test('panel_command errors are left to the Rust log',()=>{
  assert.ok(LOGGED_IN_RUST.has('panel_command'))
  assert.ok(!LOGGED_IN_RUST.has('camera_probe'))
})
