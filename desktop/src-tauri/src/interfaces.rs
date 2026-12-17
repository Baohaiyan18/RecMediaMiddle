use std::net::Ipv4Addr;

#[derive(serde::Serialize)]
pub struct Interface {
    pub(crate) index: u32,
    pub(crate) name: String,
    pub(crate) ip: Ipv4Addr,
    pub(crate) prefix: u8,
}

#[tauri::command]
pub fn camera_interfaces() -> Result<Vec<Interface>, String> {
    #[cfg(not(windows))]
    return Ok(Vec::new());

    #[cfg(windows)]
    list_ipv4().map_err(|e| e.to_string())
}

#[cfg(windows)]
fn list_ipv4() -> std::io::Result<Vec<Interface>> {
    use windows_sys::Win32::{
        NetworkManagement::{
            IpHelper::{
                FreeMibTable, GetIfEntry2, GetUnicastIpAddressTable, MIB_IF_ROW2,
                MIB_UNICASTIPADDRESS_ROW,
            },
            Ndis::IfOperStatusUp,
        },
        Networking::WinSock::{IpDadStatePreferred, AF_INET},
    };

    let mut table = std::ptr::null_mut();
    // Windows allocates a variable-length table. Copy the rows before freeing it.
    let rows = unsafe {
        let code = GetUnicastIpAddressTable(AF_INET, &mut table);
        if code != 0 {
            return Err(std::io::Error::from_raw_os_error(code as i32));
        }
        let rows = std::slice::from_raw_parts(
            std::ptr::addr_of!((*table).Table).cast::<MIB_UNICASTIPADDRESS_ROW>(),
            (*table).NumEntries as usize,
        )
        .to_vec();
        FreeMibTable(table.cast());
        rows
    };
    let mut interfaces = Vec::new();
    for row in rows {
        // AF_INET above guarantees the IPv4 member of the address union.
        let ip = Ipv4Addr::from(unsafe { row.Address.Ipv4.sin_addr.S_un.S_addr }.to_ne_bytes());
        if row.DadState != IpDadStatePreferred
            || ip.is_loopback()
            || ip.is_unspecified()
            || row.OnLinkPrefixLength > 32
        {
            continue;
        }
        let mut adapter = MIB_IF_ROW2 {
            InterfaceLuid: row.InterfaceLuid,
            ..Default::default()
        };
        // A NIC may disappear between the two calls.
        if unsafe { GetIfEntry2(&mut adapter) } != 0 || adapter.OperStatus != IfOperStatusUp {
            continue;
        }
        let end = adapter
            .Alias
            .iter()
            .position(|&c| c == 0)
            .unwrap_or(adapter.Alias.len());
        interfaces.push(Interface {
            index: row.InterfaceIndex,
            name: String::from_utf16_lossy(&adapter.Alias[..end]),
            ip,
            prefix: row.OnLinkPrefixLength,
        });
    }
    interfaces.sort_by_key(|i| (i.index, i.ip));
    Ok(interfaces)
}

#[cfg(all(test, windows))]
#[test]
fn windows_lists_only_usable_ipv4_addresses() {
    let interfaces = list_ipv4().unwrap();
    for i in interfaces {
        assert!(!i.name.is_empty() && i.index != 0);
        assert!(!i.ip.is_unspecified() && !i.ip.is_loopback() && i.prefix <= 32);
        std::net::UdpSocket::bind((i.ip, 0)).unwrap();
    }
}
