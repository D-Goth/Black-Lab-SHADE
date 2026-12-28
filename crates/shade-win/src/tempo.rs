use std::time::Duration;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::*;
use windows::core::{PCWSTR, w};

// [TMP-01]
pub struct Tempo(Option<HANDLE>);

impl Default for Tempo {
    fn default() -> Self {
        let h = unsafe { CreateWaitableTimerExW(None, PCWSTR::null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS.0) };
        Self(h.ok())
    }
}

impl Tempo {
    pub fn wait(&self, d: Duration) {
        let due = -((d.as_nanos() / 100) as i64).max(1);
        match self.0 {
            Some(h) if unsafe { SetWaitableTimer(h, &due, 0, None, None, false) }.is_ok() => {
                unsafe { WaitForSingleObject(h, 1000) };
            }
            _ => std::thread::sleep(d),
        }
    }
}

impl Drop for Tempo {
    fn drop(&mut self) {
        if let Some(h) = self.0 {
            let _ = unsafe { CloseHandle(h) };
        }
    }
}

// [TMP-02]
pub fn unbridle() {
    let s = PROCESS_POWER_THROTTLING_STATE {
        Version: PROCESS_POWER_THROTTLING_CURRENT_VERSION,
        ControlMask: PROCESS_POWER_THROTTLING_EXECUTION_SPEED | PROCESS_POWER_THROTTLING_IGNORE_TIMER_RESOLUTION,
        StateMask: 0,
    };
    let _ = unsafe {
        SetProcessInformation(GetCurrentProcess(), ProcessPowerThrottling, (&raw const s).cast(), size_of::<PROCESS_POWER_THROTTLING_STATE>() as u32)
    };
}

// [TMP-03]
pub fn ahead() {
    let _ = unsafe { SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_ABOVE_NORMAL) };
}

pub fn listening() {
    let mut n = 0;
    if unsafe { AvSetMmThreadCharacteristicsW(w!("Audio"), &mut n) }.is_err() {
        ahead();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attente_precise() {
        unbridle();
        ahead();
        let t = Tempo::default();
        let at = std::time::Instant::now();
        (0..100).for_each(|_| t.wait(Duration::from_millis(5)));
        let ms = at.elapsed().as_secs_f32() * 10.0;
        println!("attente de 5 ms : {ms:.2} ms");
        assert!((4.9..8.0).contains(&ms), "{ms}");
    }
}
