use std::ffi::c_void;
use std::net::{Ipv4Addr, Ipv6Addr};

use windows::Win32::NetworkManagement::IpHelper::*;

// [CNX-01]
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Link {
    pub pid: u32,
    pub kind: &'static str,
    pub near: String,
    pub port: u16,
    pub far: String,
    pub to: u16,
    pub state: u32,
}

impl Link {
    pub fn state(&self) -> &'static str {
        match self.state {
            0 => "",
            2 => "En écoute",
            3 | 4 => "Ouverture",
            5 => "Établie",
            11 => "Terminée",
            _ => "Fermeture",
        }
    }
}

fn port(n: u32) -> u16 {
    u16::from_be(n as u16)
}

fn four(a: u32) -> String {
    Ipv4Addr::from(a.to_ne_bytes()).to_string()
}

fn six(a: [u8; 16]) -> String {
    Ipv6Addr::from(a).to_string()
}

// [CNX-02]
fn table<T: Copy>(ask: impl Fn(Option<*mut c_void>, *mut u32) -> u32) -> Vec<T> {
    let mut n = 0u32;
    ask(None, &mut n);
    for _ in 0..5 {
        let mut b = vec![0u32; n as usize / 4 + 512];
        n = (b.len() * 4) as u32;
        if ask(Some(b.as_mut_ptr().cast()), &mut n) == 0 {
            let count = (b[0] as usize).min((b.len() * 4 - 4) / size_of::<T>());
            return unsafe { std::slice::from_raw_parts(b.as_ptr().add(1).cast::<T>(), count) }.to_vec();
        }
    }
    Vec::new()
}

pub fn all() -> Vec<Link> {
    let (v4, v6) = (2u32, 23u32);
    let tcp = |f: u32| move |b, n: *mut u32| unsafe { GetExtendedTcpTable(b, n, false, f, TCP_TABLE_OWNER_PID_ALL, 0) };
    let udp = |f: u32| move |b, n: *mut u32| unsafe { GetExtendedUdpTable(b, n, false, f, UDP_TABLE_OWNER_PID, 0) };
    let mut v = Vec::new();
    v.extend(table::<MIB_TCPROW_OWNER_PID>(tcp(v4)).into_iter().map(|r| Link {
        pid: r.dwOwningPid,
        kind: "TCP",
        near: four(r.dwLocalAddr),
        port: port(r.dwLocalPort),
        far: four(r.dwRemoteAddr),
        to: port(r.dwRemotePort),
        state: r.dwState,
    }));
    v.extend(table::<MIB_TCP6ROW_OWNER_PID>(tcp(v6)).into_iter().map(|r| Link {
        pid: r.dwOwningPid,
        kind: "TCP v6",
        near: six(r.ucLocalAddr),
        port: port(r.dwLocalPort),
        far: six(r.ucRemoteAddr),
        to: port(r.dwRemotePort),
        state: r.dwState,
    }));
    v.extend(table::<MIB_UDPROW_OWNER_PID>(udp(v4)).into_iter().map(|r| Link {
        pid: r.dwOwningPid,
        kind: "UDP",
        near: four(r.dwLocalAddr),
        port: port(r.dwLocalPort),
        ..Default::default()
    }));
    v.extend(table::<MIB_UDP6ROW_OWNER_PID>(udp(v6)).into_iter().map(|r| Link {
        pid: r.dwOwningPid,
        kind: "UDP v6",
        near: six(r.ucLocalAddr),
        port: port(r.dwLocalPort),
        ..Default::default()
    }));
    for l in v.iter_mut().filter(|l| matches!(l.state, 0 | 2)) {
        (l.far, l.to) = (String::new(), 0);
    }
    v
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connexions_du_pc() {
        let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let near = l.local_addr().unwrap();
        let _c = std::net::TcpStream::connect(near).unwrap();
        let v = all();
        let me = std::process::id();
        let mine: Vec<&Link> = v.iter().filter(|x| x.pid == me).collect();
        assert!(mine.iter().any(|x| x.state() == "En écoute" && x.port == near.port() && x.near == "127.0.0.1" && x.far.is_empty()), "{mine:?}");
        assert!(mine.iter().any(|x| x.state() == "Établie" && x.to == near.port() && x.far == "127.0.0.1"), "{mine:?}");
        assert!(v.iter().any(|x| x.kind.starts_with("UDP")));
    }
}
