export function parseIPv4(value) {
  const octets = value.trim().split('.')
  if (octets.length!==4 || octets.some(x=>!/^(0|[1-9]\d{0,2})$/.test(x) || Number(x)>255)) return null
  return octets.reduce((n,x)=>n*256+Number(x),0)
}

export function networkHint(value, nic) {
  const address = parseIPv4(value)
  if (!nic || address===null) return ''
  const local = parseIPv4(nic.ip)
  if (address===local) return 'IP trùng địa chỉ của card mạng đã chọn.'
  const size = 2 ** (32-nic.prefix)
  if (Math.floor(address/size)!==Math.floor(local/size)) return 'Khác mạng con. Kiểm tra định tuyến hoặc chọn card khác.'
  if (nic.prefix<31 && address%size===0) return 'Đây là địa chỉ mạng của card đã chọn.'
  if (nic.prefix<31 && address%size===size-1) return 'Đây là địa chỉ quảng bá của mạng đã chọn.'
  return 'Cùng mạng con. Chưa kiểm tra kết nối thiết bị.'
}
