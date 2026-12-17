use libloading::Library;
use std::{
    ptr::null_mut,
    time::{Duration, Instant},
};
use windows_sys::Win32::{Foundation::*, System::Threading::*};
type Execute = unsafe extern "system" fn(
    HANDLE,
    *const u8,
    *const u64,
    usize,
    *mut u64,
    usize,
    *mut usize,
) -> i32;
pub struct Cpu {
    lib: Library,
    handle: HANDLE,
    mutex: HANDLE,
    execute: Execute,
}
impl Cpu {
    pub fn open() -> Option<Self> {
        unsafe {
            let base = std::env::current_exe().ok()?.parent()?.to_owned();
            let module = std::fs::read(base.join("LpcACPIEC.bin")).ok()?;
            let lib = Library::new(base.join("PawnIOLib.dll")).ok()?;
            let execute = *lib.get::<Execute>(b"pawnio_execute").ok()?;
            let load = *lib
                .get::<unsafe extern "system" fn(HANDLE, *const u8, usize) -> i32>(b"pawnio_load")
                .ok()?;
            let mut handle = null_mut();
            if lib
                .get::<unsafe extern "system" fn(*mut HANDLE) -> i32>(b"pawnio_open")
                .ok()?(&mut handle)
                < 0
            {
                return None;
            }
            let mutex = CreateMutexA(null_mut(), 0, c"Global\\Access_EC".as_ptr().cast());
            let cpu = Self {
                lib,
                handle,
                mutex,
                execute,
            };
            if mutex.is_null() || load(handle, module.as_ptr(), module.len()) < 0 {
                return None;
            }
            Some(cpu)
        }
    }
    fn io(&self, args: &[u64]) -> Option<u8> {
        let read = args.len() == 1;
        let mut value = 0;
        let mut count = 0;
        let name = if read {
            c"ioctl_pio_read"
        } else {
            c"ioctl_pio_write"
        };
        let result = unsafe {
            (self.execute)(
                self.handle,
                name.as_ptr().cast(),
                args.as_ptr(),
                args.len(),
                &mut value,
                read as usize,
                &mut count,
            )
        };
        (result >= 0 && (!read || count == 1)).then_some(value as u8)
    }
    fn wait(&self, output: bool) -> Option<()> {
        let start = Instant::now();
        while start.elapsed() < Duration::from_millis(100) {
            let status = self.io(&[0x66])?;
            if if output {
                status & 1 != 0
            } else {
                status & 2 == 0
            } {
                return Some(());
            }
            std::thread::yield_now();
        }
        None
    }
    pub fn read(&self) -> Option<u8> {
        if !matches!(
            unsafe { WaitForSingleObject(self.mutex, 200) },
            WAIT_OBJECT_0 | WAIT_ABANDONED
        ) {
            return None;
        }
        let result = (|| {
            self.wait(false)?;
            self.io(&[0x66, 0x80])?;
            self.wait(false)?;
            self.io(&[0x62, 0x57])?;
            self.wait(true)?;
            self.io(&[0x62])
        })();
        unsafe { ReleaseMutex(self.mutex) };
        result.filter(|v| (1..120).contains(v))
    }
}
impl Drop for Cpu {
    fn drop(&mut self) {
        unsafe {
            if let Ok(close) = self
                .lib
                .get::<unsafe extern "system" fn(HANDLE) -> i32>(b"pawnio_close")
            {
                close(self.handle);
            }
            if !self.mutex.is_null() {
                CloseHandle(self.mutex);
            }
        }
    }
}
pub struct Gpu(Library, HANDLE);
impl Gpu {
    pub fn open() -> Option<Self> {
        unsafe {
            let lib = Library::new(r"C:\Windows\System32\nvml.dll").ok()?;
            let get = *lib
                .get::<unsafe extern "C" fn(u32, *mut HANDLE) -> i32>(
                    b"nvmlDeviceGetHandleByIndex_v2",
                )
                .ok()?;
            if lib
                .get::<unsafe extern "C" fn() -> i32>(b"nvmlInit_v2")
                .ok()?()
                != 0
            {
                return None;
            }
            let mut gpu = Self(lib, null_mut());
            (get(0, &mut gpu.1) == 0).then_some(gpu)
        }
    }
    pub fn read(&self) -> Option<u8> {
        unsafe {
            let mut temp = 0;
            let read = self
                .0
                .get::<unsafe extern "C" fn(HANDLE, u32, *mut u32) -> i32>(
                    b"nvmlDeviceGetTemperature",
                )
                .ok()?;
            (read(self.1, 0, &mut temp) == 0 && (1..120).contains(&temp)).then_some(temp as u8)
        }
    }
}
impl Drop for Gpu {
    fn drop(&mut self) {
        unsafe {
            if let Ok(stop) = self.0.get::<unsafe extern "C" fn() -> i32>(b"nvmlShutdown") {
                stop();
            }
        }
    }
}
