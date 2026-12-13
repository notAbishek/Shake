//! Which card drives the screen a window is on.
//!
//! A laptop with two cards has its screen on the processor's graphics while the title is drawn by the
//! fast card, and the pictures are copied across. DXGI does not say so: it lists the screen under
//! the card the program runs on. The display configuration names the card the screen hangs on.

use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering::Relaxed};

use windows::Win32::Devices::Display::{
    DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME, DISPLAYCONFIG_DEVICE_INFO_HEADER, DISPLAYCONFIG_MODE_INFO,
    DISPLAYCONFIG_PATH_INFO, DISPLAYCONFIG_SOURCE_DEVICE_NAME, DisplayConfigGetDeviceInfo, GetDisplayConfigBufferSizes,
    QDC_ONLY_ACTIVE_PATHS, QueryDisplayConfig,
};
use windows::Win32::Foundation::{HWND, LUID};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONEAREST, MONITORINFOEXW, MonitorFromWindow,
};

/// The card that drives `monitor`; None if the system does not say.
fn card_of(monitor: HMONITOR) -> Option<LUID> {
    let mut info = MONITORINFOEXW::default();
    info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
    let (mut paths, mut modes) = (0, 0);
    // SAFETY: `info` is as large as it says; the counts are asked for right before the arrays are made.
    unsafe {
        if !GetMonitorInfoW(monitor, (&raw mut info).cast()).as_bool() {
            return None;
        }
        GetDisplayConfigBufferSizes(QDC_ONLY_ACTIVE_PATHS, &mut paths, &mut modes).ok().ok()?;
    }
    let mut path = vec![DISPLAYCONFIG_PATH_INFO::default(); paths as usize];
    let mut mode = vec![DISPLAYCONFIG_MODE_INFO::default(); modes as usize];
    // SAFETY: the arrays hold the counts given.
    unsafe {
        QueryDisplayConfig(QDC_ONLY_ACTIVE_PATHS, &mut paths, path.as_mut_ptr(), &mut modes, mode.as_mut_ptr(), None)
            .ok()
            .ok()?;
    }
    path.iter().take(paths as usize).find_map(|p| {
        let mut name = DISPLAYCONFIG_SOURCE_DEVICE_NAME {
            header: DISPLAYCONFIG_DEVICE_INFO_HEADER {
                r#type: DISPLAYCONFIG_DEVICE_INFO_GET_SOURCE_NAME,
                size: size_of::<DISPLAYCONFIG_SOURCE_DEVICE_NAME>() as u32,
                adapterId: p.sourceInfo.adapterId,
                id: p.sourceInfo.id,
            },
            ..Default::default()
        };
        // SAFETY: the header names the structure it stands in.
        let answered = unsafe { DisplayConfigGetDeviceInfo(&mut name.header) } == 0;
        (answered && name.viewGdiDeviceName == info.szDevice).then_some(p.sourceInfo.adapterId)
    })
}

/// Whether the screen `hwnd` is on hangs on another card than `drawing`. The system is asked once per
/// screen the window is seen on (a window may move to one on the drawing card's own socket).
pub(crate) fn on_another_card(hwnd: HWND, drawing: LUID) -> bool {
    static SEEN: AtomicUsize = AtomicUsize::new(0);
    static OTHER: AtomicBool = AtomicBool::new(false);
    // SAFETY: a plain query; any handle is taken.
    let monitor = unsafe { MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) };
    if SEEN.swap(monitor.0 as usize, Relaxed) != monitor.0 as usize {
        let card = card_of(monitor);
        let other = card.is_some_and(|card| (card.LowPart, card.HighPart) != (drawing.LowPart, drawing.HighPart));
        OTHER.store(other, Relaxed);
        tracing::info!(
            screen_card = ?card.map(|c| c.LowPart),
            drawing_card = drawing.LowPart,
            another_card = other,
            "display: the card the screen hangs on"
        );
    }
    OTHER.load(Relaxed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Prints what this PC answers: on a laptop with two cards the screen's own card, not the fast one.
    #[test]
    #[ignore = "asks this PC's display configuration"]
    fn the_screens_card_is_found() {
        use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
        // SAFETY: plain queries.
        let (monitor, cards) = unsafe {
            let factory: IDXGIFactory1 = CreateDXGIFactory1().unwrap();
            let cards: Vec<_> = (0..).map_while(|i| factory.EnumAdapters1(i).ok()).map(|a| a.GetDesc1().unwrap()).collect();
            (MonitorFromWindow(HWND::default(), MONITOR_DEFAULTTONEAREST), cards)
        };
        let card = card_of(monitor).expect("no answer");
        let name = cards
            .iter()
            .find(|c| (c.AdapterLuid.LowPart, c.AdapterLuid.HighPart) == (card.LowPart, card.HighPart))
            .map(|c| String::from_utf16_lossy(&c.Description).trim_end_matches('\0').to_owned());
        println!("the main screen hangs on: {name:?}");
        assert!(name.is_some());
    }
}
