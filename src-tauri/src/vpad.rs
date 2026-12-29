// Virtual gamepad helper for Linux (uinput + evdev).
// Moss starts this helper with: --moss-vpad <device> <layout> <remap> <deadzone>

use std::ffi::CString;
use std::fs::File;
use std::os::unix::io::AsRawFd;

const EV_SYN: u16 = 0;
const EV_KEY: u16 = 1;
const EV_ABS: u16 = 3;

const ABS_X: u16 = 0;
const ABS_Y: u16 = 1;
const ABS_Z: u16 = 2;
const ABS_RX: u16 = 3;
const ABS_RY: u16 = 4;
const ABS_RZ: u16 = 5;
const ABS_GAS: u16 = 0x09;
const ABS_BRAKE: u16 = 0x0a;
const ABS_HAT0X: u16 = 0x10;
const ABS_HAT0Y: u16 = 0x11;

const BTN_SOUTH: u16 = 0x130;
const BTN_EAST: u16 = 0x131;
const BTN_NORTH: u16 = 0x133;
const BTN_WEST: u16 = 0x134;
const BTN_TL: u16 = 0x136;
const BTN_TR: u16 = 0x137;
const BTN_TL2: u16 = 0x138;
const BTN_TR2: u16 = 0x139;
const BTN_SELECT: u16 = 0x13a;
const BTN_START: u16 = 0x13b;
const BTN_MODE: u16 = 0x13c;
const BTN_THUMBL: u16 = 0x13d;
const BTN_THUMBR: u16 = 0x13e;
const BTN_DPAD_UP: u16 = 0x220;
const BTN_DPAD_DOWN: u16 = 0x221;
const BTN_DPAD_LEFT: u16 = 0x222;
const BTN_DPAD_RIGHT: u16 = 0x223;

const UI_DEV_CREATE: u64 = 0x5501;
const UI_DEV_DESTROY: u64 = 0x5502;
const UI_SET_EVBIT: u64 = 0x40045564;
const UI_SET_KEYBIT: u64 = 0x40045565;
const UI_SET_ABSBIT: u64 = 0x40045567;

const O_WRONLY: i32 = 1;
const O_NONBLOCK: i32 = 0x800;

fn ioctl(fd: i32, req: u64, arg: libc::c_ulong) -> i32 {
    unsafe { libc::ioctl(fd, req as _, arg) }
}

fn open_uinput() -> Result<i32, String> {
    let path = CString::new("/dev/uinput").map_err(|_| "bad uinput path".to_string())?;
    let fd = unsafe { libc::open(path.as_ptr(), O_WRONLY | O_NONBLOCK) };
    if fd < 0 {
        let err = std::io::Error::last_os_error();
        return Err(format!(
            "Could not open /dev/uinput ({}). Give your user access to /dev/uinput (for example with a udev rule) and try again.",
            err
        ));
    }
    Ok(fd)
}

fn setup_uinput(fd: i32) -> Result<(), String> {
    let fail = |what: &str| -> Result<(), String> {
        Err(format!(
            "uinput setup failed at {}: {}",
            what,
            std::io::Error::last_os_error()
        ))
    };
    if ioctl(fd, UI_SET_EVBIT, EV_KEY as _) < 0 {
        return fail("EV_KEY");
    }
    if ioctl(fd, UI_SET_EVBIT, EV_ABS as _) < 0 {
        return fail("EV_ABS");
    }
    let keys: &[u16] = &[
        BTN_SOUTH, BTN_EAST, BTN_NORTH, BTN_WEST, BTN_TL, BTN_TR, BTN_TL2, BTN_TR2,
        BTN_SELECT, BTN_START, BTN_MODE, BTN_THUMBL, BTN_THUMBR,
    ];
    for k in keys {
        if ioctl(fd, UI_SET_KEYBIT, *k as _) < 0 {
            return fail("keybit");
        }
    }
    let axes: &[u16] = &[
        ABS_X, ABS_Y, ABS_Z, ABS_RX, ABS_RY, ABS_RZ, ABS_HAT0X, ABS_HAT0Y,
    ];
    for a in axes {
        if ioctl(fd, UI_SET_ABSBIT, *a as _) < 0 {
            return fail("absbit");
        }
    }

    // Legacy uinput_user_dev structure (1116 bytes on 64-bit Linux: 80 name + 8 id + 4 ff + 4*256 abs arrays).
    let mut dev = [0u8; 1116];
    let name = b"Moss Virtual Gamepad";
    dev[..name.len()].copy_from_slice(name);
    // name 80 + input_id 8 = 88, ff_effects_max at 88..92, absmax starts at 92.
    dev[80..82].copy_from_slice(&0x03u16.to_le_bytes()); // BUS_USB
    dev[82..84].copy_from_slice(&0x045eu16.to_le_bytes()); // vendor
    dev[84..86].copy_from_slice(&0x028eu16.to_le_bytes()); // product (Xbox 360 pad)
    dev[86..88].copy_from_slice(&0x0114u16.to_le_bytes()); // version
    let absmax_off = 92usize;
    let min_off = absmax_off + 256;
    let fuzz_off = min_off + 256;
    let flat_off = fuzz_off + 256;
    let set_i32 = |buf: &mut [u8], off: usize, idx: usize, v: i32| {
        let p = off + idx * 4;
        buf[p..p + 4].copy_from_slice(&v.to_le_bytes());
    };
    for idx in [ABS_X, ABS_Y, ABS_RX, ABS_RY] {
        set_i32(&mut dev, absmax_off, idx as usize, 32767);
        set_i32(&mut dev, min_off, idx as usize, -32768);
    }
    for idx in [ABS_Z, ABS_RZ] {
        set_i32(&mut dev, absmax_off, idx as usize, 255);
        set_i32(&mut dev, min_off, idx as usize, 0);
    }
    for idx in [ABS_HAT0X, ABS_HAT0Y] {
        set_i32(&mut dev, absmax_off, idx as usize, 1);
        set_i32(&mut dev, min_off, idx as usize, -1);
    }
    let _ = (fuzz_off, flat_off);
    let written = unsafe { libc::write(fd, dev.as_ptr() as *const _, dev.len()) };
    if written < 0 {
        return fail("write device");
    }
    if ioctl(fd, UI_DEV_CREATE, 0) < 0 {
        return fail("UI_DEV_CREATE");
    }
    Ok(())
}

fn write_event(fd: i32, kind: u16, code: u16, value: i32) {
    // struct input_event on 64-bit Linux: timeval(16) + type(2) + code(2) + value(4)
    let mut buf = [0u8; 24];
    buf[16..18].copy_from_slice(&kind.to_le_bytes());
    buf[18..20].copy_from_slice(&code.to_le_bytes());
    buf[20..24].copy_from_slice(&value.to_le_bytes());
    unsafe {
        let _ = libc::write(fd, buf.as_ptr() as *const _, buf.len());
    }
}

fn deadzone(v: i32, dz_pct: i32) -> i32 {
    if dz_pct <= 0 {
        return v;
    }
    let dz = (32767.0 * (dz_pct.min(50) as f64) / 100.0) as i32;
    if v.abs() <= dz {
        0
    } else {
        let sign = if v < 0 { -1 } else { 1 };
        let scaled = ((v.abs() - dz) as f64 * 32767.0 / (32767.0 - dz as f64)).round() as i32;
        sign * scaled.min(32767)
    }
}

fn open_device(path: &str) -> Result<File, String> {
    File::open(path).map_err(|e| {
        format!(
            "Could not open controller device {}: {}. Check that your user can read /dev/input devices.",
            path, e
        )
    })
}

pub fn run_cli(args: &[String]) -> i32 {
    // args: <exe> --moss-vpad <device> <layout> <remap> <deadzone>
    if args.len() < 6 || args[1] != "--moss-vpad" {
        eprintln!("Moss virtual pad: not enough arguments.");
        return 2;
    }
    let device = &args[2];
    let _layout = &args[3];
    let remap = args[4].as_str();
    let dz_pct: i32 = args[5].parse().unwrap_or(15);
    if let Err(e) = run(device, remap, dz_pct) {
        eprintln!("{}", e);
        return 1;
    }
    0
}

fn run(device: &str, remap: &str, dz_pct: i32) -> Result<(), String> {
    let file = open_device(device)?;
    let ufd = open_uinput()?;
    setup_uinput(ufd)?;
    let rfd = file.as_raw_fd();
    let swap_ab = remap == "swap_ab" || remap == "swap_both";
    let swap_xy = remap == "swap_xy" || remap == "swap_both";

    let mut up = false;
    let mut down = false;
    let mut left = false;
    let mut right = false;
    let mut buf = [0u8; 24];
    loop {
        let n = unsafe { libc::read(rfd, buf.as_mut_ptr() as *mut _, buf.len()) };
        if n <= 0 {
            break;
        }
        if n < 24 {
            continue;
        }
        let kind = u16::from_le_bytes([buf[16], buf[17]]);
        let code = u16::from_le_bytes([buf[18], buf[19]]);
        let value = i32::from_le_bytes([buf[20], buf[21], buf[22], buf[23]]);

        match kind {
            EV_SYN => write_event(ufd, EV_SYN, code, value),
            EV_KEY => {
                let mapped = match code {
                    BTN_SOUTH if swap_ab => BTN_EAST,
                    BTN_EAST if swap_ab => BTN_SOUTH,
                    BTN_NORTH if swap_xy => BTN_WEST,
                    BTN_WEST if swap_xy => BTN_NORTH,
                    BTN_DPAD_UP => {
                        up = value != 0;
                        write_event(ufd, EV_ABS, ABS_HAT0Y, if up { -1 } else if down { 1 } else { 0 });
                        continue;
                    }
                    BTN_DPAD_DOWN => {
                        down = value != 0;
                        write_event(ufd, EV_ABS, ABS_HAT0Y, if down { 1 } else if up { -1 } else { 0 });
                        continue;
                    }
                    BTN_DPAD_LEFT => {
                        left = value != 0;
                        write_event(ufd, EV_ABS, ABS_HAT0X, if left { -1 } else if right { 1 } else { 0 });
                        continue;
                    }
                    BTN_DPAD_RIGHT => {
                        right = value != 0;
                        write_event(ufd, EV_ABS, ABS_HAT0X, if right { 1 } else if left { -1 } else { 0 });
                        continue;
                    }
                    other => other,
                };
                write_event(ufd, EV_KEY, mapped, value);
            }
            EV_ABS => match code {
                ABS_X | ABS_RX | ABS_Y | ABS_RY => {
                    write_event(ufd, EV_ABS, code, deadzone(value, dz_pct))
                }
                ABS_GAS => write_event(ufd, EV_ABS, ABS_RZ, value.clamp(0, 255)),
                ABS_BRAKE => write_event(ufd, EV_ABS, ABS_Z, value.clamp(0, 255)),
                other => write_event(ufd, EV_ABS, other, value),
            },
            _ => {}
        }
    }
    let _ = ioctl(ufd, UI_DEV_DESTROY, 0);
    unsafe {
        libc::close(ufd);
    }
    Ok(())
}
