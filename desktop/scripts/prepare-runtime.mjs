// Chuẩn bị src-tauri/runtime/ để đóng gói vào bộ cài (npm run release).
//
//   node scripts/prepare-runtime.mjs [--node <node.exe>] [--ffmpeg <ffmpeg.exe>] [--require-ffmpeg]
//
// - Node.js: mặc định chép node.exe đang chạy script này. Nên dùng bản giải nén từ
//   gói zip chính thức để có kèm LICENSE.
// - FFmpeg: lấy từ --ffmpeg hoặc biến MIDDLE_FFMPEG_BUNDLE. Không có thì bộ cài không kèm
//   FFmpeg và ứng dụng dùng FFmpeg trên PATH. Chặn bản build có --enable-nonfree vì
//   không được phép phân phối lại.
import { createHash } from 'node:crypto'
import { execFileSync } from 'node:child_process'
import { copyFileSync, existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs'
import { basename, dirname, join, resolve } from 'node:path'
import { fileURLToPath } from 'node:url'

const root = resolve(dirname(fileURLToPath(import.meta.url)), '..')
const out = join(root, 'src-tauri', 'runtime')
const args = process.argv.slice(2)
const option = name => { const i = args.indexOf(name); return i >= 0 ? args[i + 1] : undefined }
const warnings = []
const warn = message => { warnings.push(message); console.warn('CẢNH BÁO: ' + message) }

function run(exe, argv) {
  return execFileSync(exe, argv, { encoding: 'utf8', windowsHide: true, stdio: ['ignore', 'pipe', 'pipe'] })
}
function sha256(file) { return createHash('sha256').update(readFileSync(file)).digest('hex') }
function licenses(dir) {
  if (!existsSync(dir)) return []
  return readdirSync(dir).filter(n => /^(license|copying|readme)/i.test(n)).map(n => join(dir, n))
}

rmSync(out, { recursive: true, force: true })
const manifest = { prepared: new Date().toISOString(), components: {} }

// Node.js
const node = resolve(option('--node') ?? process.execPath)
if (!existsSync(node)) throw new Error(`Không thấy node.exe: ${node}`)
const [arch, version] = run(node, ['-p', 'process.arch+" "+process.version']).trim().split(' ')
if (arch !== 'x64') throw new Error(`node.exe phải là x64, đang là ${arch}`)
mkdirSync(join(out, 'node'), { recursive: true })
copyFileSync(node, join(out, 'node', 'node.exe'))
const nodeLicenses = licenses(dirname(node))
for (const f of nodeLicenses) copyFileSync(f, join(out, 'node', basename(f)))
if (!nodeLicenses.length) warn(`Không thấy LICENSE cạnh ${node}. Dùng node từ gói zip chính thức trước khi phát hành.`)
manifest.components.node = { version, source: node, sha256: sha256(join(out, 'node', 'node.exe')) }
console.log(`Node.js ${version} ← ${node}`)

// FFmpeg
const ffmpeg = option('--ffmpeg') ?? process.env.MIDDLE_FFMPEG_BUNDLE
if (ffmpeg) {
  const exe = resolve(ffmpeg)
  if (!existsSync(exe)) throw new Error(`Không thấy ffmpeg.exe: ${exe}`)
  const report = run(exe, ['-hide_banner', '-version'])
  const first = report.split(/\r?\n/)[0]
  if (/--enable-nonfree/.test(report)) throw new Error('FFmpeg build có --enable-nonfree, không được phân phối lại. Dùng bản LGPL hoặc GPL.')
  const license = /--enable-gpl/.test(report) ? 'GPL' : 'LGPL'
  if (license === 'GPL') warn('FFmpeg là bản GPL. Kiểm tra nghĩa vụ giấy phép trước khi phát hành, hoặc dùng bản LGPL.')
  const target = join(out, 'ffmpeg')
  mkdirSync(target, { recursive: true })
  // Bản "shared" cần các DLL cạnh ffmpeg.exe.
  const dir = dirname(exe)
  copyFileSync(exe, join(target, 'ffmpeg.exe'))
  for (const n of readdirSync(dir).filter(n => /\.dll$/i.test(n))) copyFileSync(join(dir, n), join(target, n))
  const ffLicenses = [...licenses(dir), ...licenses(dirname(dir))]
  for (const f of ffLicenses) copyFileSync(f, join(target, basename(f)))
  if (!ffLicenses.length) warn('Không thấy LICENSE/COPYING của FFmpeg. Thêm vào trước khi phát hành.')
  manifest.components.ffmpeg = { version: first, license, source: exe, sha256: sha256(join(target, 'ffmpeg.exe')) }
  console.log(`FFmpeg (${license}) ← ${exe}`)
} else if (args.includes('--require-ffmpeg')) {
  throw new Error('Thiếu FFmpeg: truyền --ffmpeg <ffmpeg.exe> hoặc đặt MIDDLE_FFMPEG_BUNDLE.')
} else {
  warn('Bộ cài không kèm FFmpeg: RTSP, SDI và Live View cần FFmpeg trên PATH máy khách.')
}

manifest.warnings = warnings
writeFileSync(join(out, 'manifest.json'), JSON.stringify(manifest, null, 2) + '\n')
console.log(`Đã chuẩn bị ${out}${warnings.length ? ` · ${warnings.length} cảnh báo` : ''}`)
