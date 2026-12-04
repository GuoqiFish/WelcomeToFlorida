//! Aligns an opt-in host Present trace with independently captured desktop frames.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::Path;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::DXGI_FORMAT;
use windows::Win32::Graphics::Gdi::ClientToScreen;
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, GetForegroundWindow};
use windows::core::HRESULT;
use windows_sys::Win32::System::Performance::QueryPerformanceCounter;

use super::{HostList, font::colours};

const X: u32 = 8;
const Y: u32 = 120;
const CELL: u32 = 4;
const WIDTH: u32 = 48 * CELL;
const HEIGHT: u32 = 8;
const SYNC: u8 = 0xd3;

pub(super) fn qpc() -> i64 {
    let mut value = 0;
    // SAFETY: a writable counter value.
    unsafe { QueryPerformanceCounter(&mut value) };
    value
}

pub(super) struct FrameTrace {
    file: BufWriter<File>,
    serial: u32,
    last_flush: std::time::Instant,
}

impl FrameTrace {
    pub(super) fn open() -> Option<Self> {
        let path = std::env::var_os("VICTORY_FRAME_TRACE")?;
        match Self::create(Path::new(&path)) {
            Ok(trace) => Some(trace),
            Err(error) => {
                tracing::warn!(?path, %error, "could not open the display trace");
                None
            }
        }
    }

    fn create(path: &Path) -> std::io::Result<Self> {
        let mut file = BufWriter::new(File::create_new(path)?);
        writeln!(
            file,
            "serial,guest,qpc_before,qpc_return,hr,draws,dispatches,dlss,buffer_w,buffer_h,client_x,client_y,client_w,client_h,foreground,stamped"
        )?;
        file.flush()?;
        Ok(Self {
            file,
            serial: 0,
            last_flush: std::time::Instant::now(),
        })
    }

    pub(super) fn flush(&mut self) -> std::io::Result<()> {
        self.file.flush()?;
        self.last_flush = std::time::Instant::now();
        Ok(())
    }

    pub(super) fn stamp(
        &mut self,
        copy: &HostList,
        back: &ID3D12Resource,
        format: DXGI_FORMAT,
        size: (u32, u32),
    ) -> bool {
        self.serial += 1;
        let Some(pixels) = colours(format) else {
            return false;
        };
        if size.0 < X + WIDTH || size.1 < Y + HEIGHT || self.serial > 0xff_ffff {
            return false;
        }
        let pixel_size = pixels[0].len();
        let pitch = (WIDTH as usize * pixel_size).next_multiple_of(256);
        let bytes = pitch * HEIGHT as usize;
        let Some((upload, offset, mapped)) = copy.scratch_at((bytes + 256) as u64) else {
            return false;
        };
        let padding = (offset.next_multiple_of(512) - offset) as usize;
        let id = self.serial.to_be_bytes();
        let data = [SYNC, id[1], id[2], id[3]];
        let check = crc16(&data).to_be_bytes();
        let code = [data[0], data[1], data[2], data[3], check[0], check[1]];
        // SAFETY: the whole aligned footprint is inside the list's scratch allocation.
        let rows = unsafe { std::slice::from_raw_parts_mut(mapped.add(padding), bytes) };
        let (row, rest) = rows.split_at_mut(pitch);
        for (x, pixel) in row
            .chunks_exact_mut(pixel_size)
            .take(WIDTH as usize)
            .enumerate()
        {
            let bit = x / CELL as usize;
            pixel.copy_from_slice(pixels[((code[bit / 8] >> (7 - bit % 8)) & 1) as usize]);
        }
        for other in rest.chunks_exact_mut(pitch) {
            other[..WIDTH as usize * pixel_size]
                .copy_from_slice(&row[..WIDTH as usize * pixel_size]);
        }
        // SAFETY: the live upload and back buffer are retained by the list. The back buffer is in COPY_DEST.
        unsafe {
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&upload),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: offset + padding as u64,
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: format,
                            Width: WIDTH,
                            Height: HEIGHT,
                            Depth: 1,
                            RowPitch: pitch as u32,
                        },
                    },
                },
            };
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(back),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    SubresourceIndex: 0,
                },
            };
            copy.list.CopyTextureRegion(&to, X, Y, 0, &from, None);
        }
        true
    }

    pub(super) fn present(
        &mut self,
        frame: u64,
        before: i64,
        after: i64,
        hr: HRESULT,
        hwnd: HWND,
        (width, height): (u32, u32),
        stamped: bool,
    ) {
        let mut client = RECT::default();
        let mut origin = POINT::default();
        // SAFETY: live window and writable output structures.
        let foreground = unsafe {
            let _ = GetClientRect(hwnd, &mut client);
            let _ = ClientToScreen(hwnd, &mut origin);
            GetForegroundWindow() == hwnd
        };
        let draws = crate::draw::drawn();
        let dispatches = crate::draw::dispatched();
        let dlss = crate::streamline::evaluations_for_display_trace();
        let result = writeln!(self.file,
            "{},{frame},{before},{after},{},{draws},{dispatches},{dlss},{width},{height},{},{},{},{},{},{}",
            self.serial, hr.0, origin.x, origin.y, client.right, client.bottom,
            u8::from(foreground), u8::from(stamped),
        ).and_then(|()| {
            if self.last_flush.elapsed().as_secs_f64() >= 0.5 {
                self.flush()?;
            }
            Ok(())
        });
        if let Err(error) = result {
            tracing::warn!(%error, "could not write a display trace row");
        }
    }
}

fn crc16(data: &[u8]) -> u16 {
    let mut crc = 0xffffu16;
    for &byte in data {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            crc = if crc & 0x8000 == 0 {
                crc << 1
            } else {
                (crc << 1) ^ 0x1021
            };
        }
    }
    crc
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn display_trace_preserves_existing_files_and_writes_present_fields() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("host-presents.csv");
        let mut trace = FrameTrace::create(&path).unwrap();
        assert!(
            matches!(FrameTrace::create(&path), Err(error) if error.kind() == std::io::ErrorKind::AlreadyExists)
        );
        trace.serial = 7;
        trace.present(
            11,
            123,
            456,
            HRESULT(0),
            HWND::default(),
            (1920, 1080),
            true,
        );
        trace.flush().unwrap();

        let csv = std::fs::read_to_string(path).unwrap();
        let mut lines = csv.lines();
        let headers: Vec<_> = lines.next().unwrap().split(',').collect();
        let values: Vec<_> = lines.next().unwrap().split(',').collect();
        assert_eq!(headers.len(), values.len());
        let row: std::collections::HashMap<_, _> = headers.into_iter().zip(values).collect();
        assert_eq!(row["serial"], "7");
        assert_eq!(row["guest"], "11");
        assert_eq!(row["qpc_before"], "123");
        assert_eq!(row["qpc_return"], "456");
        assert_eq!(row["hr"], "0");
        assert_eq!(row["buffer_w"], "1920");
        assert_eq!(row["buffer_h"], "1080");
        assert_eq!(row["stamped"], "1");
    }

    #[test]
    fn display_marker_checksum_matches_the_capture_decoder() {
        assert_eq!(crc16(b"123456789"), 0x29b1);
        assert_eq!(crc16(&[SYNC, 0, 0, 1]), 0xa73e);
    }
}
