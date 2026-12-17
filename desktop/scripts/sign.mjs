// Ký số Authenticode cho exe và bộ cài. Tauri gọi qua bundle.windows.signCommand
// (tauri.release.conf.json, chạy trong src-tauri): node ../scripts/sign.mjs <file>
//
// Chọn chứng chỉ bằng biến môi trường:
//   MIDDLE_SIGN_PFX + MIDDLE_SIGN_PASSWORD   file .pfx (CI giải mã từ secret)
//   MIDDLE_SIGN_THUMBPRINT                   chứng chỉ trong Windows cert store (token EV, máy ký)
//   MIDDLE_SIGN_TIMESTAMP                    máy chủ timestamp RFC 3161 (mặc định DigiCert)
//   MIDDLE_SIGNTOOL                          đường dẫn signtool.exe (mặc định tìm trong Windows Kits)
//   MIDDLE_SIGN_REQUIRED=1                   báo lỗi thay vì bỏ qua khi thiếu chứng chỉ
import { execFileSync } from 'node:child_process'
import { existsSync, readdirSync } from 'node:fs'
import { join } from 'node:path'

const file = process.argv[2]
if (!file || !existsSync(file)) {
  console.error(`sign.mjs: không thấy file cần ký: ${file}`)
  process.exit(1)
}
const env = process.env
const credential = env.MIDDLE_SIGN_PFX ? ['/f', env.MIDDLE_SIGN_PFX, ...(env.MIDDLE_SIGN_PASSWORD ? ['/p', env.MIDDLE_SIGN_PASSWORD] : [])]
  : env.MIDDLE_SIGN_THUMBPRINT ? ['/sha1', env.MIDDLE_SIGN_THUMBPRINT]
  : null

if (!credential) {
  const message = `sign.mjs: chưa cấu hình chứng chỉ, KHÔNG ký ${file}`
  if (env.MIDDLE_SIGN_REQUIRED === '1') {
    console.error(message)
    process.exit(1)
  }
  console.warn(message)
  process.exit(0)
}

function signtool() {
  if (env.MIDDLE_SIGNTOOL) return env.MIDDLE_SIGNTOOL
  const kits = join(env['ProgramFiles(x86)'] ?? 'C:\\Program Files (x86)', 'Windows Kits', '10', 'bin')
  const versions = existsSync(kits) ? readdirSync(kits).filter(v => /^10\./.test(v)).sort((a, b) => b.localeCompare(a, undefined, { numeric: true })) : []
  for (const v of versions) {
    const exe = join(kits, v, 'x64', 'signtool.exe')
    if (existsSync(exe)) return exe
  }
  return 'signtool.exe'
}

const timestamp = env.MIDDLE_SIGN_TIMESTAMP ?? 'http://timestamp.digicert.com'
const args = ['sign', '/fd', 'sha256', '/tr', timestamp, '/td', 'sha256', '/d', 'Middle Control', ...credential, file]
try {
  // Không in tham số: có mật khẩu .pfx.
  execFileSync(signtool(), args, { stdio: ['ignore', 'pipe', 'pipe'], windowsHide: true })
  console.log(`sign.mjs: đã ký ${file}`)
} catch (e) {
  const output = `${e.stdout ?? ''}${e.stderr ?? ''}`.replaceAll(env.MIDDLE_SIGN_PASSWORD || '\0', '***')
  console.error(`sign.mjs: ký thất bại ${file}\n${output || e.message}`)
  process.exit(1)
}
