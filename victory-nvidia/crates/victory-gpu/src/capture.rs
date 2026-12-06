//! Presented frames written to PNG files, to see what reaches the screen:
//! with `VICTORY_CAPTURE=<folder>`, every frame whose number is a power of
//! two (the frames the log reports) is saved as `frame-<n>.png`, at half
//! size. Only in builds with diagnostics.

use std::path::PathBuf;

use windows::Win32::Graphics::Direct3D12::*;
use windows::Win32::Graphics::Dxgi::Common::*;
use windows::core::Interface;

/// The folder frames go to, if capturing.
pub(crate) fn folder() -> Option<&'static PathBuf> {
    static FOLDER: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    FOLDER
        .get_or_init(|| std::env::var_os("VICTORY_CAPTURE").map(PathBuf::from))
        .as_ref()
}

/// Captures one DLSS pair per sampled recording interval, or one pair on
/// its own when only the DLSS trigger is used.
pub(crate) fn claim_dlss_colour() -> Option<&'static PathBuf> {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static FOLDER: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    static CLAIMED: AtomicU32 = AtomicU32::new(0);
    let folder = FOLDER.get_or_init(|| {
        std::env::var_os("VICTORY_DLSS_COLOUR_PROBE").filter(|path| !path.is_empty()).map(PathBuf::from)
    }).as_ref()?;
    let bit = if gpu_presents_on() {
        scene_sample()?.1
    } else {
        if CLAIMED.load(Relaxed) != 0 || std::fs::remove_file(folder.join("dlss-colour.trigger")).is_err() {
            return None;
        }
        1
    };
    (CLAIMED.fetch_or(bit, Relaxed) & bit == 0).then_some(folder)
}

/// A tightly packed colour crop or buffer sample to save when the host list lands.
pub(crate) struct ColourBack {
    buffer: ID3D12Resource,
    path: PathBuf,
    row_bytes: usize,
    pitch: usize,
    rows: usize,
    stamp: Option<ColourStamp>,
}

struct ColourStamp {
    timestamp: GpuTimestamp,
    texture: usize,
    list: usize,
}

struct GpuTimestamp {
    queries: ID3D12QueryHeap,
    frequency: u64,
}

impl GpuTimestamp {
    fn new(host: &crate::host::Host, list: &ID3D12GraphicsCommandList) -> Option<Self> {
        // SAFETY: plain queries and object creation on live D3D12 objects.
        unsafe {
            if list.GetType() != D3D12_COMMAND_LIST_TYPE_DIRECT {
                return None;
            }
            let frequency = host.queue().GetTimestampFrequency().ok()?;
            if frequency == 0 {
                return None;
            }
            let mut queries = None;
            host.device.CreateQueryHeap(
                &D3D12_QUERY_HEAP_DESC { Type: D3D12_QUERY_HEAP_TYPE_TIMESTAMP, Count: 1, NodeMask: 0 },
                &mut queries,
            ).ok()?;
            Some(Self { queries: queries?, frequency })
        }
    }

    fn record(&self, list: &ID3D12GraphicsCommandList, buffer: &ID3D12Resource, offset: u64) {
        // SAFETY: an open direct list and a readback buffer with eight bytes at this aligned offset.
        unsafe {
            list.EndQuery(&self.queries, D3D12_QUERY_TYPE_TIMESTAMP, 0);
            list.ResolveQueryData(&self.queries, D3D12_QUERY_TYPE_TIMESTAMP, 0, 1, buffer, offset);
        }
    }
}

/// A timestamp at the end of the list that copies or composites a host Present.
pub(crate) struct PresentBack {
    timestamp: GpuTimestamp,
    buffer: ID3D12Resource,
    path: PathBuf,
    colour: Option<ColourBack>,
}

impl PresentBack {
    pub(crate) fn record(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        folder: &std::path::Path,
        frame: u64,
        back: &ID3D12Resource,
    ) -> Option<Self> {
        let timestamp = GpuTimestamp::new(host, list)?;
        let buffer = host.read_back_buffer(size_of::<u64>() as u64)?;
        let colour = capture_present_colour(frame).then(|| {
            ColourBack::record(
                host, list, back, D3D12_RESOURCE_STATE_PRESENT.0 as u32,
                folder, frame, "present-buffer", false,
            )
        }).flatten();
        timestamp.record(list, &buffer, 0);
        Some(Self { timestamp, buffer, path: folder.join(format!("present-{frame}.gpu.txt")), colour })
    }

    pub(crate) fn save(self) {
        if let Some(colour) = self.colour {
            colour.save();
        }
        let mut pointer = std::ptr::null_mut();
        // SAFETY: the list's fence completed and the buffer holds one timestamp.
        let ticks = unsafe {
            if self.buffer.Map(0, None, Some(&mut pointer)).is_err() {
                return;
            }
            let ticks = (!pointer.is_null()).then(|| pointer.cast::<u64>().read_unaligned());
            self.buffer.Unmap(0, Some(&D3D12_RANGE::default()));
            ticks
        };
        if let Some(ticks) = ticks
            && let Err(error) = std::fs::write(
                &self.path, format!("ticks={ticks}\nfrequency={}\n", self.timestamp.frequency),
            )
        {
            tracing::warn!(%error, path = %self.path.display(), "could not save the GPU present timestamp");
        }
    }
}

/// Coordinates refer to the 1280x720 scene input, including for an upscaled output.
fn parse_colour_rect(value: &str) -> Option<[u32; 4]> {
    let mut edges = value.split(',').map(|edge| edge.trim().parse::<u32>().ok());
    let [left, top, right, bottom] = [edges.next()??, edges.next()??, edges.next()??, edges.next()??];
    (edges.next().is_none() && left < right && top < bottom && right <= 1280 && bottom <= 720)
        .then_some([left, top, right, bottom])
}

fn colour_rect(width: u32, height: u32) -> [u32; 4] {
    static RECT: std::sync::OnceLock<Option<[u32; 4]>> = std::sync::OnceLock::new();
    if let Some([left, top, right, bottom]) = *RECT.get_or_init(|| {
        let value = std::env::var("VICTORY_CAPTURE_COLOUR_RECT").ok()?;
        let rect = parse_colour_rect(&value);
        if rect.is_none() {
            tracing::warn!(%value, "invalid VICTORY_CAPTURE_COLOUR_RECT, using the default crop");
        }
        rect
    }) {
        return [left * width / 1280, top * height / 720, right * width / 1280, bottom * height / 720];
    }
    [width * 47 / 100, height * 24 / 100, width * 76 / 100, height * 73 / 100]
}

impl ColourBack {
    pub(crate) fn buffer(host: &crate::host::Host, bytes: usize, path: PathBuf) -> Option<Self> {
        if bytes == 0 {
            return None;
        }
        let buffer = host.read_back_buffer(bytes as u64)?;
        Some(Self { buffer, path, row_bytes: bytes, pitch: bytes, rows: 1, stamp: None })
    }

    /// The source has to be in a state that permits a buffer copy.
    pub(crate) fn copy_buffer(&self, list: &ID3D12GraphicsCommandList, source: &ID3D12Resource, offset: u64) {
        // SAFETY: the caller retains the readable source and its validated range through execution.
        unsafe { list.CopyBufferRegion(&self.buffer, 0, source, offset, self.row_bytes as u64) };
    }

    pub(crate) fn record_buffer(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        shadow: &crate::shadow::Shadow,
        address: u64,
        bytes: usize,
        path: PathBuf,
    ) -> Option<Self> {
        let offset = shadow.offset(address);
        if offset.checked_add(bytes as u64)? > shadow.width() {
            return None;
        }
        let back = Self::buffer(host, bytes, path)?;
        // The caller keeps the shadow SRV through execution. As with
        // the scale in TileDrawBack, its promoted read states permit this copy.
        back.copy_buffer(list, &shadow.buffer, offset);
        Some(back)
    }

    pub(crate) fn record(
        host: &crate::host::Host,
        list: &ID3D12GraphicsCommandList,
        texture: &ID3D12Resource,
        state: u32,
        folder: &std::path::Path,
        id: u64,
        stage: &str,
        dlss: bool,
    ) -> Option<Self> {
        // SAFETY: the caller holds a live texture.
        let desc = unsafe { texture.GetDesc() };
        let exposure = !dlss && stage.starts_with("exposure-");
        let exposure_curve = exposure
            && desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE1D
            && desc.Format == DXGI_FORMAT_R32_FLOAT
            && (desc.Width, desc.Height) == (4096, 1);
        let exposure_value = exposure
            && desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D
            && desc.Format == DXGI_FORMAT_R32G32B32A32_FLOAT
            && (desc.Width, desc.Height) == (1, 1);
        let tone_binding = !dlss && stage.starts_with("tone-srv-");
        let tone_depth = tone_binding && stage == "tone-srv-256"
            && matches!(desc.Format, DXGI_FORMAT_R32G8X24_TYPELESS | DXGI_FORMAT_D32_FLOAT_S8X24_UINT
                | DXGI_FORMAT_R32_FLOAT_X8X24_TYPELESS | DXGI_FORMAT_R32_TYPELESS
                | DXGI_FORMAT_D32_FLOAT | DXGI_FORMAT_R32_FLOAT);
        let tone_noise = tone_binding && stage == "tone-srv-0-168"
            && desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && desc.Width <= 128
            && desc.Height <= 128 && (1..=64).contains(&desc.DepthOrArraySize);
        let volume = tone_binding && desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE3D
            && matches!((desc.Width, desc.Height, desc.DepthOrArraySize), (33, 33, 33) | (64, 64, 64) | (30, 17, 32));
        let image = desc.Dimension == D3D12_RESOURCE_DIMENSION_TEXTURE2D && desc.DepthOrArraySize == 1;
        if !(image || exposure_curve || volume || tone_noise) || desc.SampleDesc.Count != 1 {
            tracing::info!(id, stage, ?desc, "colour probe skipped incompatible texture");
            return None;
        }
        let tile_mask = !dlss && desc.Format == DXGI_FORMAT_R32_UINT
            && desc.Width <= 128 && desc.Height <= 128;
        let phone_video = !dlss && stage.starts_with("phone-video-")
            && matches!((desc.Width, desc.Height), (736, 1280) | (368, 640) | (1, 1));
        let whole_texture = tile_mask || phone_video || exposure_curve || exposure_value || tone_noise
            || (tone_binding && desc.Width <= 960 && desc.Height <= 540);
        if !whole_texture && !matches!((desc.Width, desc.Height), (1280, 720) | (1920, 1080)) {
            return None;
        }
        let (pixel_bytes, encoding) = match desc.Format {
            DXGI_FORMAT_R16G16B16A16_FLOAT => (8, "rgba16f"),
            DXGI_FORMAT_R16G16_FLOAT if tone_binding || (!dlss && stage.starts_with("phone-sample-uv-")) => (4, "rg16f"),
            DXGI_FORMAT_R32G32B32A32_FLOAT if tone_binding || ((phone_video || exposure_value) && (desc.Width, desc.Height) == (1, 1)) => (16, "rgba32f"),
            DXGI_FORMAT_R16_FLOAT if tone_binding => (2, "r16f"),
            DXGI_FORMAT_R11G11B10_FLOAT if tone_binding => (4, "r11g11b10f"),
            _ if tone_depth => (4, "r32f"),
            DXGI_FORMAT_R32_FLOAT if exposure_curve => (4, "r32f"),
            DXGI_FORMAT_R8G8B8A8_TYPELESS | DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB
                if !dlss => (4, "rgba8"),
            DXGI_FORMAT_R10G10B10A2_TYPELESS | DXGI_FORMAT_R10G10B10A2_UNORM
                if matches!(stage, "tone-output" | "present-buffer") => (4, "r10g10b10a2"),
            DXGI_FORMAT_B8G8R8A8_UNORM if stage == "present-buffer" => (4, "bgra8"),
            DXGI_FORMAT_R32_UINT if tile_mask => (4, "r32u"),
            DXGI_FORMAT_R8_UNORM | DXGI_FORMAT_R8_TYPELESS if phone_video || tone_noise => (1, "r8"),
            DXGI_FORMAT_R8G8_UNORM | DXGI_FORMAT_R8G8_TYPELESS if tone_noise => (2, "rg8"),
            _ => return None,
        };
        let full = desc.Width as u32;
        // Small inputs have their own coordinates. Scene buffers share one crop.
        let [left, top, right, bottom] = if whole_texture || tone_depth || (!dlss && stage == "tone-input") {
            [0, 0, full, desc.Height]
        } else {
            colour_rect(full, desc.Height)
        };
        let width = right - left;
        let height = bottom - top;
        let row_bytes = width as usize * pixel_bytes;
        let depth = if volume { u32::from(desc.DepthOrArraySize) } else { 1 };
        let slices = if tone_noise { u32::from(desc.DepthOrArraySize) } else { 1 };
        let whole_subresource = tone_depth || tone_noise;
        let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
            Offset: 0,
            Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                Format: desc.Format,
                Width: width,
                Height: height,
                Depth: depth,
                RowPitch: row_bytes.next_multiple_of(D3D12_TEXTURE_DATA_PITCH_ALIGNMENT as usize) as u32,
            },
        };
        if whole_subresource {
            let mut rows = 0;
            let mut bytes = 0;
            // SAFETY: the description is from the live texture and the outputs cover one subresource.
            unsafe {
                host.device.GetCopyableFootprints(
                    &desc, 0, 1, 0, Some(&mut footprint), Some(&mut rows), Some(&mut bytes), None,
                );
            }
            if rows != height || bytes != row_bytes as u64 || footprint.Footprint.Depth != 1 {
                tracing::info!(id, stage, ?desc, ?footprint, rows, bytes, "colour probe skipped incompatible footprint");
                return None;
            }
        }
        let pitch = footprint.Footprint.RowPitch as usize;
        let slice_pitch = pitch * height as usize * depth as usize;
        if slices > 1 && slice_pitch % D3D12_TEXTURE_DATA_PLACEMENT_ALIGNMENT as usize != 0 {
            return None;
        }
        let rows = height as usize * depth as usize * slices as usize;
        let payload = pitch * rows;
        let stamp = GpuTimestamp::new(host, list).map(|timestamp| ColourStamp {
            timestamp, texture: texture.as_raw() as usize, list: list.as_raw() as usize,
        });
        let tail = if stamp.is_some() { size_of::<u64>() } else { 0 };
        let buffer = host.read_back_buffer((payload + tail) as u64)?;
        let area = D3D12_BOX { left, top, front: 0, right, bottom, back: depth };
        let prior = D3D12_RESOURCE_STATES(state as i32);
        let copy = D3D12_RESOURCE_STATE_COPY_SOURCE;
        // SAFETY: the box is inside the texture and the row-aligned
        // footprint fits the readback buffer. Restore the list's known state.
        unsafe {
            if prior != copy {
                list.ResourceBarrier(&[crate::host::transition(texture, prior, copy)]);
            }
            for slice in 0..slices {
                let from = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(texture),
                    Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { SubresourceIndex: slice * u32::from(desc.MipLevels) },
                };
                let to = D3D12_TEXTURE_COPY_LOCATION {
                    pResource: std::mem::transmute_copy(&buffer),
                    Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                    Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 { PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: slice as u64 * slice_pitch as u64,
                        ..footprint
                    } },
                };
                let source_box = (!whole_subresource).then_some(&area as *const D3D12_BOX);
                list.CopyTextureRegion(&to, 0, 0, 0, &from, source_box);
            }
            if let Some(stamp) = &stamp {
                // The row-aligned payload ends on an eight-byte boundary.
                stamp.timestamp.record(list, &buffer, payload as u64);
            }
            if prior != copy {
                list.ResourceBarrier(&[crate::host::transition(texture, copy, prior)]);
            }
        }
        let prefix = if dlss { "dlss" } else { "scene" };
        let extent = if volume || tone_noise { format!("{width}x{height}x{}", depth * slices) } else { format!("{width}x{height}") };
        let path = folder.join(format!("{prefix}-{id}-{stage}-{left}-{top}-{extent}.{encoding}"));
        Some(Self { buffer, path, row_bytes, pitch, rows, stamp })
    }

    pub(crate) fn save(&self) {
        let mut pointer = std::ptr::null_mut();
        // SAFETY: the list's fence completed and the buffer covers the crop.
        let (packed, ticks) = unsafe {
            if self.buffer.Map(0, None, Some(&mut pointer)).is_err() {
                return;
            }
            if pointer.is_null() {
                self.buffer.Unmap(0, None);
                return;
            }
            let padded = std::slice::from_raw_parts(pointer.cast::<u8>(), self.pitch * self.rows);
            let mut packed = Vec::with_capacity(self.row_bytes * self.rows);
            for row in padded.chunks_exact(self.pitch) {
                packed.extend_from_slice(&row[..self.row_bytes]);
            }
            let ticks = self.stamp.as_ref().map(|_| {
                pointer.cast::<u8>().add(self.pitch * self.rows).cast::<u64>().read_unaligned()
            });
            self.buffer.Unmap(0, None);
            (packed, ticks)
        };
        if let Err(error) = std::fs::write(&self.path, packed) {
            tracing::warn!(%error, path = %self.path.display(), "could not save colour probe");
            return;
        }
        if let (Some(stamp), Some(ticks)) = (&self.stamp, ticks) {
            let path = self.path.with_extension("gpu.txt");
            let meta = format!(
                "ticks={ticks}\nfrequency={}\ntexture={:#x}\nlist={:#x}\n",
                stamp.timestamp.frequency, stamp.texture, stamp.list,
            );
            if let Err(error) = std::fs::write(&path, meta) {
                tracing::warn!(%error, path = %path.display(), "could not save colour probe timestamp");
            }
        }
    }
}

/// GPU coverage for one recorded draw of the material being investigated.
pub(crate) struct TileDrawBack {
    path: PathBuf,
    metadata: String,
    statistics: ID3D12QueryHeap,
    occlusion: ID3D12QueryHeap,
    buffer: ID3D12Resource,
    has_scale: bool,
}

impl TileDrawBack {
    const STATS_BYTES: usize = size_of::<D3D12_QUERY_DATA_PIPELINE_STATISTICS>();
    const BYTES: usize = Self::STATS_BYTES + size_of::<u64>();

    pub(crate) fn begin(
        list: &ID3D12GraphicsCommandList, path: PathBuf, metadata: String, scale: Option<(&ID3D12Resource, u64)>,
    ) -> Option<Self> {
        let host = crate::host::host()?;
        let scale_bytes = if scale.is_some() { 16 } else { 0 };
        let buffer = host.read_back_buffer(Self::BYTES as u64 + scale_bytes)?;
        // SAFETY: an open direct list and separate query heaps for the two counters.
        unsafe {
            if list.GetType() != D3D12_COMMAND_LIST_TYPE_DIRECT {
                return None;
            }
            let make = |kind| {
                let mut heap: Option<ID3D12QueryHeap> = None;
                host.device.CreateQueryHeap(
                    &D3D12_QUERY_HEAP_DESC { Type: kind, Count: 1, NodeMask: 0 },
                    &mut heap,
                ).ok()?;
                heap
            };
            let statistics = make(D3D12_QUERY_HEAP_TYPE_PIPELINE_STATISTICS)?;
            let occlusion = make(D3D12_QUERY_HEAP_TYPE_OCCLUSION)?;
            if let Some((source, offset)) = scale {
                // The source is a shadow buffer of this draw's SRV. Its
                // promoted read states include the copy source access.
                list.CopyBufferRegion(&buffer, Self::BYTES as u64, source, offset, scale_bytes);
            }
            list.BeginQuery(&statistics, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, 0);
            list.BeginQuery(&occlusion, D3D12_QUERY_TYPE_OCCLUSION, 0);
            Some(Self { path, metadata, statistics, occlusion, buffer, has_scale: scale.is_some() })
        }
    }

    pub(crate) fn end(&self, list: &ID3D12GraphicsCommandList) {
        // SAFETY: the same open list and queries begun by begin. Both results
        // fit in the readback buffer and start at eight-byte-aligned offsets.
        unsafe {
            list.EndQuery(&self.occlusion, D3D12_QUERY_TYPE_OCCLUSION, 0);
            list.EndQuery(&self.statistics, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, 0);
            list.ResolveQueryData(&self.statistics, D3D12_QUERY_TYPE_PIPELINE_STATISTICS, 0, 1, &self.buffer, 0);
            list.ResolveQueryData(&self.occlusion, D3D12_QUERY_TYPE_OCCLUSION, 0, 1, &self.buffer, Self::STATS_BYTES as u64);
        }
    }

    pub(crate) fn save(&self) {
        let mut data = std::ptr::null_mut();
        let range = D3D12_RANGE { Begin: 0, End: Self::BYTES + if self.has_scale { 16 } else { 0 } };
        // SAFETY: the list completed and the result offsets fit its buffer.
        let (stats, samples, scale) = unsafe {
            if self.buffer.Map(0, Some(&range), Some(&mut data)).is_err() {
                return;
            }
            if data.is_null() {
                self.buffer.Unmap(0, None);
                return;
            }
            let stats = data.cast::<D3D12_QUERY_DATA_PIPELINE_STATISTICS>().read_unaligned();
            let samples = data.cast::<u8>().add(Self::STATS_BYTES).cast::<u64>().read_unaligned();
            let scale = self.has_scale.then(|| {
                data.cast::<u8>().add(Self::BYTES).cast::<[f32; 4]>().read_unaligned()
            });
            self.buffer.Unmap(0, None);
            (stats, samples, scale)
        };
        let text = format!(
            "{}ia_vertices={}\nia_primitives={}\nvs_invocations={}\nps_invocations={}\nsamples={}\nscale={scale:?}\n",
            self.metadata, stats.IAVertices, stats.IAPrimitives, stats.VSInvocations, stats.PSInvocations, samples,
        );
        if let Err(error) = std::fs::write(&self.path, text) {
            tracing::warn!(%error, path = %self.path.display(), "could not save material draw coverage");
        }
    }
}

/// Frames listed in `VICTORY_CAPTURE_FRAMES` (comma-separated): saved
/// too, and their draws traced at debug level.
pub(crate) fn listed(n: u64) -> bool {
    static LIST: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    let named = LIST
        .get_or_init(|| {
            let list = std::env::var("VICTORY_CAPTURE_FRAMES").unwrap_or_default();
            list.split(',')
                .filter_map(|f| f.trim().parse().ok())
                .collect()
        })
        .contains(&n);
    // `VICTORY_CAPTURE_WORLD`: also the 2nd and the 6th frame after the first
    // one that ran 500 draws or more (a title's first 3D frames: their
    // numbers depend on how long the menus were shown), and the 30th and
    // the 80th (the title opens with a cutscene made in the
    // engine: later shots of it, in case the first is dark by design).
    //
    // `VICTORY_CAPTURE_WORLD_ALSO` (comma-separated): more frames counted
    // from that first one (the title's blue patches show from
    // about the 118th frame on, when the window's model has arrived and
    // the reflections hold values: none of the four above has them).
    static ALSO: std::sync::OnceLock<Vec<u64>> = std::sync::OnceLock::new();
    let also = ALSO.get_or_init(|| {
        let list = std::env::var("VICTORY_CAPTURE_WORLD_ALSO").unwrap_or_default();
        list.split(',')
            .filter_map(|f| f.trim().parse().ok())
            .collect()
    });
    let first = WORLD.load(std::sync::atomic::Ordering::Relaxed);
    let after = n.wrapping_sub(first);
    named || first != u64::MAX && ([2, 6, 30, 80].contains(&after) || also.contains(&after))
}

/// With a capture folder, for the frames [`listed`] or triggered: `what` is added to
/// the frame's `frame-<n>-ops.txt`, one line per draw, dispatch, copy or
/// drop in the order recorded (the title records on several threads, so
/// lines of different lists interleave; each names its list). The file
/// says which pass writes which target, to find the pass whose output
/// stays empty.
#[cfg(feature = "diagnostics")]
pub(crate) fn op(list: usize, what: impl FnOnce() -> String) {
    use std::io::Write;
    let frame = crate::queue::presented() + 1;
    if !listed(frame) && !ops_triggered(frame) {
        // Before the world: the last lines are kept, and written out when
        // it starts (`before-world-ops.txt`): what the title drew just
        // before (the title shows a title card there, whose text
        // did not show).
        if world_on() && WORLD.load(std::sync::atomic::Ordering::Relaxed) == u64::MAX {
            // At most 300 lines of a frame: the world's first frame alone
            // (thousands of operations, recorded before it is known to be
            // the world's) pushed everything before it out.
            static IN_FRAME: std::sync::Mutex<(u64, u32)> = std::sync::Mutex::new((0, 0));
            {
                let mut in_frame = IN_FRAME.lock().unwrap_or_else(|e| e.into_inner());
                if in_frame.0 != frame {
                    *in_frame = (frame, 0);
                }
                in_frame.1 += 1;
                if in_frame.1 > 300 {
                    return;
                }
            }
            let what = what();
            let mut ring = RING.lock().unwrap_or_else(|e| e.into_inner());
            if ring.len() >= RING_LINES {
                ring.pop_front();
            }
            ring.push_back(format!("frame {frame} list {list:#x} {what}"));
        }
        return;
    }
    let Some(folder) = folder() else {
        return;
    };
    static FILE: std::sync::Mutex<Option<(u64, u64, std::fs::File)>> = std::sync::Mutex::new(None);
    let what = what();
    let mut file = FILE.lock().unwrap_or_else(|e| e.into_inner());
    if file.as_ref().is_none_or(|f| f.0 != frame) {
        let Ok(made) = std::fs::File::create(folder.join(format!("frame-{frame}-ops.txt"))) else {
            return;
        };
        *file = Some((frame, 0, made));
    }
    if let Some((_, n, f)) = file.as_mut() {
        *n += 1;
        let _ = writeln!(f, "{n} list {list:#x} {what}");
    }
}

/// The last lines of [`op`] before the world.
#[cfg(feature = "diagnostics")]
static RING: std::sync::Mutex<std::collections::VecDeque<String>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());
#[cfg(feature = "diagnostics")]
const RING_LINES: usize = 6000;

/// Whether `VICTORY_CAPTURE_WORLD` is set.
fn world_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| std::env::var_os("VICTORY_CAPTURE_WORLD").is_some())
}

/// The first frame that ran 500 draws or more (`VICTORY_CAPTURE_WORLD`).
static WORLD: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(u64::MAX);

/// Records command metadata for three frames after a foreground capture
/// script puts `ops.trigger` in `VICTORY_CAPTURE`. Command tracing alone
/// does not change list submission or fence ordering.
static OPS_START: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn arm_ops(frame: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if gpu_presents_on()
        || OPS_START.load(Relaxed) != 0
        || !*ENABLED.get_or_init(|| crate::switch::on("VICTORY_CAPTURE_OPS_TRIGGER"))
    {
        return;
    }
    if let Some(folder) = folder()
        && std::fs::remove_file(folder.join("ops.trigger")).is_ok()
    {
        let start = frame + 1;
        OPS_START.store(start, Relaxed);
        if phone_sequence() {
            tracing::info!(start, end = start + ops_window() - 1, "command capture armed");
        } else {
            tracing::info!(start, end = start + 2, "capturing three frames of command metadata");
        }
    }
}

fn ops_triggered(frame: u64) -> bool {
    use std::sync::atomic::Ordering::Relaxed;
    if gpu_presents_on() {
        return scene_sample().is_some();
    }
    let start = OPS_START.load(Relaxed);
    start != 0 && frame.wrapping_sub(start) < ops_window()
}

fn ops_window() -> u64 {
    if phone_sequence() { 12 } else { 3 }
}

pub(crate) fn phone_sequence() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::switch::on("VICTORY_CAPTURE_PHONE_SEQUENCE"))
}

#[derive(Clone, Copy)]
pub(crate) enum SceneColourPass {
    Material,
    Lighting,
    Tiles,
    Tone,
}

pub(crate) fn tone_colour_on() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::switch::on("VICTORY_CAPTURE_TONE_COLOUR"))
}

pub(crate) fn trace_tone_colour(frame: u64) -> bool {
    tone_colour_on() && ops_triggered(frame)
}

fn capture_present_colour(frame: u64) -> bool {
    let first = SCENE_FIRST_PRESENT.load(std::sync::atomic::Ordering::Relaxed);
    tone_colour_on() && first != 0 && (1..=SCENE_MARKER_FRAMES).contains(&frame.wrapping_sub(first))
}

fn scene_colour_enabled() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::switch::on("VICTORY_CAPTURE_SCENE_COLOUR"))
}

const SCENE_SAMPLE_FRAMES: u64 = 4;
// Lists can finish translating ahead of their own present. Leave room to
// bracket lists recorded while the last sample interval was open.
const SCENE_MARKER_FRAMES: u64 = SCENE_SAMPLE_FRAMES + 2;
static SCENE_FIRST_PRESENT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static SCENE_LAST_PRESENT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn gpu_presents_on() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::switch::on("VICTORY_CAPTURE_GPU_PRESENTS"))
}

fn scene_sample() -> Option<(u64, u32)> {
    use std::sync::atomic::Ordering::{Acquire, Relaxed};
    let last = SCENE_LAST_PRESENT.load(Acquire);
    let first = SCENE_FIRST_PRESENT.load(Relaxed);
    let offset = last.checked_sub(first)?;
    (first != 0 && offset < SCENE_SAMPLE_FRAMES).then(|| (last, 1 << offset))
}

/// Select the first host Present after the trigger and mark a bounded run
/// of adjacent Presents on the same graphics queue as the colour readbacks.
pub(crate) fn present_boundary_folder(frame: u64) -> Option<&'static PathBuf> {
    if !gpu_presents_on() {
        return None;
    }
    let folder = folder()?;
    let first = SCENE_FIRST_PRESENT.load(std::sync::atomic::Ordering::Relaxed);
    let wanted = if first == 0 {
        folder.join("ops.trigger").is_file()
    } else {
        frame.wrapping_sub(first) <= SCENE_MARKER_FRAMES
    };
    wanted.then_some(folder)
}

/// Called under the presenter lock, once the list is on the host queue.
/// Recording workers may be several guest Present calls ahead of this point.
pub(crate) fn present_boundary_sent(frame: u64, marked: bool) {
    use std::sync::atomic::Ordering::{Relaxed, Release};
    if !gpu_presents_on() {
        return;
    }
    if SCENE_FIRST_PRESENT.load(Relaxed) == 0 {
        if !marked {
            return;
        }
        SCENE_FIRST_PRESENT.store(frame, Relaxed);
        if let Some(folder) = folder() {
            let _ = std::fs::remove_file(folder.join("ops.trigger"));
        }
        tracing::info!(frame, last_marker = frame + SCENE_MARKER_FRAMES, "GPU scene capture armed");
    }
    SCENE_LAST_PRESENT.store(frame, Release);
}

/// Take one set of inputs from each selected deferred pass per sampled
/// recording interval. The legacy probe takes only the first set.
pub(crate) fn claim_scene_colour(frame: u64, pass: SceneColourPass) -> Option<(&'static PathBuf, u64)> {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static CLAIMED: [AtomicU32; 4] = [const { AtomicU32::new(0) }; 4];
    if !scene_colour_enabled() {
        return None;
    }
    let folder = folder()?;
    let (label, bit) = if gpu_presents_on() {
        scene_sample()?
    } else {
        if !ops_triggered(frame) {
            return None;
        }
        (frame, 1)
    };
    (CLAIMED[pass as usize].fetch_or(bit, Relaxed) & bit == 0).then_some((folder, label))
}

pub(crate) fn claim_tile_draw(frame: u64) -> Option<(&'static PathBuf, u32)> {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static CLAIMED: AtomicU32 = AtomicU32::new(0);
    if !scene_colour_enabled() || !ops_triggered(frame) {
        return None;
    }
    let folder = folder()?;
    let index = CLAIMED.fetch_update(Relaxed, Relaxed, |count| (count < 4).then_some(count + 1)).ok()?;
    Some((folder, index))
}

#[derive(Clone, Copy)]
pub(crate) enum GBufferWriters {
    Emissive,
    Materials,
}

fn gbuffer_capture_mode(name: &str) -> Option<GBufferWriters> {
    match std::env::var_os(name)?.to_str() {
        Some("0") => None,
        Some("materials") => Some(GBufferWriters::Materials),
        _ => Some(GBufferWriters::Emissive),
    }
}

/// Arm the list-level capture of emissive (1) or albedo and emissive (materials).
pub(crate) fn trace_gbuffer_writers(frame: u64) -> Option<GBufferWriters> {
    static MODE: std::sync::OnceLock<Option<GBufferWriters>> = std::sync::OnceLock::new();
    let mode = *MODE.get_or_init(|| gbuffer_capture_mode("VICTORY_CAPTURE_GBUFFER_WRITERS"));
    mode.filter(|_| ops_triggered(frame))
}

/// With `materials`, bracket both attachments for the pixel shaders in
/// `VICTORY_LIST_SLOTS`.
pub(crate) fn trace_gbuffer_draws(frame: u64) -> Option<GBufferWriters> {
    static MODE: std::sync::OnceLock<Option<GBufferWriters>> = std::sync::OnceLock::new();
    let mode = *MODE.get_or_init(|| gbuffer_capture_mode("VICTORY_CAPTURE_GBUFFER_DRAWS"));
    mode.filter(|_| ops_triggered(frame))
}

pub(crate) fn trace_phone_video(frame: u64) -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::switch::on("VICTORY_CAPTURE_PHONE_VIDEO")) && ops_triggered(frame)
}

pub(crate) fn claim_phone_video() -> Option<(&'static PathBuf, u32)> {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static CLAIMED: AtomicU32 = AtomicU32::new(0);
    let folder = folder()?;
    let index = CLAIMED.fetch_update(Relaxed, Relaxed, |count| (count < 2).then_some(count + 1)).ok()?;
    Some((folder, index))
}

pub(crate) fn trace_exposure(frame: u64) -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| crate::switch::on("VICTORY_CAPTURE_EXPOSURE")) && ops_triggered(frame)
}

/// Limit the probe to four writes to the alternating exposure history.
pub(crate) fn claim_exposure() -> Option<(&'static PathBuf, u32)> {
    use std::sync::atomic::{AtomicU32, Ordering::Relaxed};
    static CLAIMED: AtomicU32 = AtomicU32::new(0);
    let folder = folder()?;
    let index = CLAIMED.fetch_update(Relaxed, Relaxed, |count| (count < 4).then_some(count + 1)).ok()?;
    Some((folder, index))
}

/// Keep the writer census to a small number of asynchronous readback pairs.
pub(crate) fn claim_gbuffer_writer() -> Option<(&'static PathBuf, u32)> {
    static CLAIMED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    claim_gbuffer_sample(&CLAIMED)
}

/// Selected draws get their own quota so a frame with many lists can still
/// capture the shaders requested by the operator.
pub(crate) fn claim_gbuffer_material_draw() -> Option<(&'static PathBuf, u32)> {
    static CLAIMED: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    claim_gbuffer_sample(&CLAIMED)
}

fn claim_gbuffer_sample(claimed: &std::sync::atomic::AtomicU32) -> Option<(&'static PathBuf, u32)> {
    use std::sync::atomic::Ordering::Relaxed;

    let folder = folder()?;
    let index = claimed.fetch_update(Relaxed, Relaxed, |count| (count < 16).then_some(count + 1)).ok()?;
    Some((folder, index))
}

/// At the present of `frame`: the draws run on the host so far.
pub(crate) fn frame_drew(frame: u64, drawn: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    static LAST: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let before = LAST.swap(drawn, Relaxed);
    arm_ops(frame);
    if world_on()
        && drawn.saturating_sub(before) >= 500
        && WORLD.compare_exchange(u64::MAX, frame, Relaxed, Relaxed).is_ok()
    {
        tracing::info!(frame, "the first frame of 500 draws or more: frames {} and {} are captured", frame + 2, frame + 6);
        #[cfg(feature = "diagnostics")]
        if let Some(folder) = folder() {
            let lines: Vec<String> = std::mem::take(&mut *RING.lock().unwrap_or_else(|e| e.into_inner())).into();
            let _ = std::fs::write(folder.join("before-world-ops.txt"), lines.join("
"));
        }
    }
}

/// Whether frame `n` is saved.
pub(crate) fn wanted(n: u64) -> bool {
    static AUTO_PNG: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    if !*AUTO_PNG.get_or_init(|| std::env::var_os("VICTORY_CAPTURE_AUTO_PNG").is_none_or(|v| v != "0")) {
        return listed(n);
    }
    // Before the world, with `VICTORY_CAPTURE_WORLD`: every 16th frame too
    // (small pictures of menus, loading screens and title cards).
    let before_world = world_on() && n.is_multiple_of(16) && WORLD.load(std::sync::atomic::Ordering::Relaxed) == u64::MAX;
    // In the world: every 8th frame's picture, a timeline of the opening
    // cutscene (its shots do not fall on the same frame numbers from run to
    // run, so single frames cannot be compared between runs).
    let first = WORLD.load(std::sync::atomic::Ordering::Relaxed);
    let in_world = world_on() && first != u64::MAX && n > first && (n - first).is_multiple_of(8);
    folder().is_some() && (n.is_power_of_two() || listed(n) || before_world || in_world)
}

/// Saves 8-bit RGBA or BGRA rows (`pitch` bytes apart) as frame `n`.
pub(crate) fn save(n: u64, width: u32, height: u32, pitch: usize, bgra: bool, rows: &[u8]) {
    save_as(&format!("frame-{n}"), width, height, pitch, bgra, rows);
}

/// Saves 8-bit RGBA or BGRA rows as `<name>.png`, at half size.
fn save_as(name: &str, width: u32, height: u32, pitch: usize, bgra: bool, rows: &[u8]) {
    let Some(folder) = folder() else { return };
    let (w, h) = ((width / 2).max(1), (height / 2).max(1));
    // Filter byte 0 per row, then RGB of every other pixel of every other row.
    let mut raw = Vec::with_capacity((w as usize * 3 + 1) * h as usize);
    for y in 0..h as usize {
        raw.push(0);
        let row = &rows[(2 * y).min(height as usize - 1) * pitch..];
        for x in 0..w as usize {
            let p = &row[(2 * x).min(width as usize - 1) * 4..][..3];
            if bgra {
                raw.extend([p[2], p[1], p[0]]);
            } else {
                raw.extend_from_slice(p);
            }
        }
    }
    let png = encode(w, h, &raw);
    let path = folder.join(format!("{name}.png"));
    match std::fs::write(&path, png) {
        Ok(()) => tracing::info!(path = %path.display(), "frame saved"),
        Err(e) => tracing::warn!(error = %e, path = %path.display(), "frame not saved"),
    }
}

/// A PNG of `width * height` pixels of 8-bit RGB.
pub(crate) fn png(width: u32, height: u32, rgb: &[u8]) -> Vec<u8> {
    let row = width as usize * 3;
    let mut raw = Vec::with_capacity((row + 1) * height as usize);
    for line in rgb.chunks_exact(row.max(1)) {
        raw.push(0);
        raw.extend_from_slice(line);
    }
    encode(width, height, &raw)
}

/// A PNG of rows of RGB, each behind its filter byte.
fn encode(w: u32, h: u32, raw: &[u8]) -> Vec<u8> {
    let mut png = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut header = Vec::new();
    header.extend(w.to_be_bytes());
    header.extend(h.to_be_bytes());
    header.extend([8, 2, 0, 0, 0]); // 8-bit RGB
    chunk(&mut png, b"IHDR", &header);
    let mut compressed = vec![0u8; zlib_rs::compress_bound(raw.len())];
    let (idat, rc) = zlib_rs::compress_slice(&mut compressed, raw, zlib_rs::DeflateConfig::new(3));
    debug_assert_eq!(rc, zlib_rs::ReturnCode::Ok);
    chunk(&mut png, b"IDAT", idat);
    chunk(&mut png, b"IEND", &[]);
    png
}

fn chunk(png: &mut Vec<u8>, kind: &[u8; 4], data: &[u8]) {
    png.extend((data.len() as u32).to_be_bytes());
    let start = png.len();
    png.extend(kind);
    png.extend(data);
    let crc = crc32(&png[start..]);
    png.extend(crc.to_be_bytes());
}

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = !0u32;
    for &b in bytes {
        crc ^= u32::from(b);
        for _ in 0..8 {
            crc = (crc >> 1) ^ (0xedb8_8320 & (crc & 1).wrapping_neg());
        }
    }
    !crc
}

/// Records a copy of `texture` (in the copy-source state) into a
/// readback buffer.
pub(crate) fn read_back(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    texture: &ID3D12Resource,
) -> Option<(ID3D12Resource, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)> {
    read_back_of(device, list, texture, 0)
}

/// As [`read_back`], of subresource `sub` (the stencil plane of a
/// one-level, one-slice depth-stencil texture is subresource 1).
fn read_back_of(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    texture: &ID3D12Resource,
    sub: u32,
) -> Option<(ID3D12Resource, D3D12_PLACED_SUBRESOURCE_FOOTPRINT)> {
    let mut footprint = D3D12_PLACED_SUBRESOURCE_FOOTPRINT::default();
    let mut total = 0;
    // SAFETY: a live texture; outputs for one subresource.
    unsafe {
        let desc = texture.GetDesc();
        device.GetCopyableFootprints(
            &desc,
            sub,
            1,
            0,
            Some(&mut footprint),
            None,
            None,
            Some(&mut total),
        );
    }
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_READBACK,
        ..Default::default()
    };
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: total,
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let mut buffer: Option<ID3D12Resource> = None;
    // SAFETY: plain creation; an open list; locations naming live resources.
    unsafe {
        device
            .CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut buffer,
            )
            .ok()?;
        let buffer = buffer?;
        let to = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(&buffer),
            Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                PlacedFootprint: footprint,
            },
        };
        let from = D3D12_TEXTURE_COPY_LOCATION {
            pResource: std::mem::transmute_copy(texture),
            Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
            Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                SubresourceIndex: sub,
            },
        };
        list.CopyTextureRegion(&to, 0, 0, 0, &from, None);
        Some((buffer, footprint))
    }
}

/// Saves a frame read back by [`read_back`] (8-bit color only).
pub(crate) fn save_read_back(
    frame: u64,
    buffer: &ID3D12Resource,
    footprint: &D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
) {
    let f = footprint.Footprint;
    let bgra = match f.Format {
        DXGI_FORMAT_R8G8B8A8_UNORM | DXGI_FORMAT_R8G8B8A8_UNORM_SRGB => false,
        DXGI_FORMAT_B8G8R8A8_UNORM | DXGI_FORMAT_B8G8R8A8_UNORM_SRGB => true,
        other => {
            tracing::warn!(format = other.0, "frame not saved: not 8-bit color");
            return;
        }
    };
    let mut data = std::ptr::null_mut();
    // SAFETY: the copy finished (every submission is waited for); the
    // mapping spans the footprint's rows.
    unsafe {
        if buffer.Map(0, None, Some(&mut data)).is_err() {
            return;
        }
        let len = f.RowPitch as usize * f.Height as usize;
        let rows = std::slice::from_raw_parts(data.cast::<u8>(), len);
        save(frame, f.Width, f.Height, f.RowPitch as usize, bgra, rows);
        buffer.Unmap(0, None);
    }
}

/// With `VICTORY_DUMP_TARGETS` set: title textures the frames listed in
/// `VICTORY_CAPTURE_FRAMES` render to or write, in first-use order, saved
/// at that frame's present as `frame-<n>-<i>-<resource>-<w>x<h>-f<format>.png`
/// (what each holds at the end of the frame; formats normalized to show
/// structure: floats scaled by their largest value, depth by its range).
/// The host copies are held: the title may release a target before the
/// frame is presented.
struct DumpTarget {
    resource: usize,
    host: std::sync::Arc<crate::resource::HostTexture>,
    memory: Option<(u64, u64)>,
}

static TARGETS: std::sync::Mutex<Vec<DumpTarget>> = std::sync::Mutex::new(Vec::new());

fn dump_on() -> bool {
    static ON: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ON.get_or_init(|| folder().is_some() && crate::switch::on("VICTORY_DUMP_TARGETS"))
}

/// Notes a title texture the frame being built renders to or writes.
pub(crate) fn note_target(resource: crate::object::This) {
    let frame = crate::queue::presented() + 1;
    let all_targets = dump_on() && listed(frame);
    let narrow = ops_triggered(frame).then(target_filter).flatten();
    if resource.is_null() || (!all_targets && narrow.is_none()) {
        return;
    }
    let Some(copy) = crate::resource::host_copy(resource) else { return };
    if !all_targets && let Some(shape) = narrow {
        // SAFETY: the host copy holds a live resource.
        let d = unsafe { copy.texture.GetDesc() };
        if (d.Width, d.Height, d.Format.0) != shape
            || d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D
            || d.SampleDesc.Count != 1
            || d.DepthOrArraySize != 1
        {
            return;
        }
    }
    let mut targets = TARGETS.lock().unwrap_or_else(|e| e.into_inner());
    if (all_targets || targets.is_empty()) && !targets.iter().any(|target| target.resource == resource as usize) {
        let memory = narrow.and_then(|_| {
            let (address, desc) = crate::resource::texture_memory(resource)?;
            let bytes = crate::resource::texture_layout(&desc).map_or(1, |layout| layout.size);
            Some((address as u64, bytes))
        });
        targets.push(DumpTarget { resource: resource as usize, host: copy, memory });
    }
}

/// One matching RGBA8 or D24S8 texture per armed frame. The size limit keeps the
/// readback bounded even if the foreground watcher matches the wrong shot.
fn target_filter() -> Option<(u64, u32, i32)> {
    static FILTER: std::sync::OnceLock<Option<(u64, u32, i32)>> = std::sync::OnceLock::new();
    *FILTER.get_or_init(|| {
        let request = std::env::var("VICTORY_CAPTURE_OPS_TARGET").ok()?;
        let (size, format) = request.split_once(':')?;
        let (width, height) = size.split_once('x')?;
        let width: u64 = width.parse().ok()?;
        let height: u32 = height.parse().ok()?;
        let format: i32 = format.parse().ok()?;
        (matches!(format, 27..=29 | 44) && matches!(width.checked_mul(u64::from(height)), Some(1..=1_048_576)))
            .then_some((width, height, format))
    })
}

pub(crate) fn target_triggered(frame: u64) -> bool {
    ops_triggered(frame) && target_filter().is_some()
}

/// Report the selected render target's state at list boundaries. In the
/// experimental run, leave a longer window for foreground frame sampling.
pub(crate) fn target_state_probe(frame: u64) -> Option<((u64, u32, i32), bool)> {
    use std::sync::atomic::Ordering::Relaxed;
    static MODE: std::sync::OnceLock<Option<bool>> = std::sync::OnceLock::new();
    let fix = (*MODE.get_or_init(|| {
        match std::env::var("VICTORY_PROBE_TARGET_SRV").as_deref() {
            Ok("0") => Some(false),
            Ok("1") => Some(true),
            _ => None,
        }
    }))?;
    let first = OPS_START.load(Relaxed);
    let frames = if fix { 40 } else { 3 };
    if first == 0 || frame.wrapping_sub(first) >= frames {
        return None;
    }
    let shape = target_filter()?;
    matches!(shape.2, 27..=29).then_some((shape, fix))
}

/// At the present of frame `frame`: saves the noted targets.
pub(crate) fn dump_targets(frame: u64) {
    use std::sync::atomic::Ordering::Relaxed;
    let targets = std::mem::take(&mut *TARGETS.lock().unwrap_or_else(|e| e.into_inner()));
    let Some(host) = crate::host::host() else { return };
    for (i, target) in targets.iter().enumerate() {
        let texture = &target.host.texture;
        // SAFETY: a live resource.
        let d = unsafe { texture.GetDesc() };
        if d.SampleDesc.Count > 1 || d.Dimension != D3D12_RESOURCE_DIMENSION_TEXTURE2D {
            continue;
        }
        // Every submission has run; the dump's list moves it there and back.
        let state = target.host.state.load(Relaxed);
        if let Some((address, bytes)) = target.memory && let Some(folder) = folder() {
            let report = crate::descriptor::dump_target_slots(target.resource, address, bytes, frame, texture)
                .unwrap_or_else(|| "No active title view heap could be inspected.\n".to_owned());
            let name = format!("frame-{frame}-{:x}-target-slots.txt", target.resource);
            if let Err(error) = std::fs::write(folder.join(name), format!("host state={state:#x}\n{report}")) {
                tracing::warn!(%error, frame, "could not save filtered target bindings");
            }
        }
        dump_one(host, texture, state, frame, i, target.resource as crate::object::This, &d);
    }
}

fn dump_one(
    host: &crate::host::Host,
    texture: &ID3D12Resource,
    state: u32,
    frame: u64,
    i: usize,
    resource: crate::object::This,
    d: &D3D12_RESOURCE_DESC,
) {
    let Ok(list) = host.new_list() else { return };
    let state = D3D12_RESOURCE_STATES(crate::host::legal_state(texture, state) as i32);
    let copy = D3D12_RESOURCE_STATE_COPY_SOURCE;
    // SAFETY: an open list of ours and a live texture.
    let read = unsafe {
        if state != copy {
            list.list
                .ResourceBarrier(&[crate::host::transition(texture, state, copy)]);
        }
        let read = read_back(&host.device, &list.list, texture);
        // The stencil plane of a depth-stencil target, which the title's
        // lighting reads (material class in the low bits; 0x08 "inside a
        // room", which the lamps of a room are multiplied by): the plane
        // after the depth plane of a one-level, one-slice texture.
        let stencil = (matches!(d.Format.0, 19..=22 | 44..=47)
            && d.MipLevels == 1
            && d.DepthOrArraySize == 1)
            .then(|| read_back_of(&host.device, &list.list, texture, 1))
            .flatten();
        if state != copy {
            list.list
                .ResourceBarrier(&[crate::host::transition(texture, copy, state)]);
        }
        (read, stencil)
    };
    let (read, stencil) = read;
    list.close();
    host.execute(&[&list]);
    if let Some((buffer, footprint)) = stencil {
        stencil_values(&buffer, &footprint, frame, resource);
    }
    let Some((buffer, footprint)) = read else { return };
    let f = footprint.Footprint;
    let mut data = std::ptr::null_mut();
    // SAFETY: the copy finished; the mapping spans the footprint's rows.
    unsafe {
        if buffer.Map(0, None, Some(&mut data)).is_err() {
            return;
        }
        if data.is_null() {
            buffer.Unmap(0, None);
            return;
        }
        let pitch = f.RowPitch as usize;
        let rows = std::slice::from_raw_parts(data.cast::<u8>(), pitch * f.Height as usize);
        let name = format!(
            "frame-{frame}-{i:02}-{resource:?}-{}x{}-f{}",
            d.Width, d.Height, d.Format.0
        );
        if target_triggered(frame)
            && Some((d.Width, d.Height, d.Format.0)) == target_filter()
            && let Some(folder) = folder()
        {
            let row_bytes = f.Width as usize * 4;
            let mut packed = Vec::with_capacity(row_bytes * f.Height as usize);
            for row in rows.chunks_exact(pitch) {
                packed.extend_from_slice(&row[..row_bytes]);
            }
            let extension = if d.Format.0 == 44 { "d24x8" } else { "rgba8" };
            if let Err(error) = std::fs::write(folder.join(format!("{name}.{extension}")), packed) {
                tracing::warn!(%error, ?resource, frame, "could not save filtered target");
            }
        }
        // A 24-bit depth plane comes back as 32-bit words: which depth values
        // (low 24 bits) and which top bytes it holds, the most common first.
        if matches!(d.Format.0, 44..=47) {
            let mut depths = std::collections::HashMap::<u32, u32>::new();
            let mut tops = std::collections::HashMap::<u32, u32>::new();
            for y in 0..f.Height as usize {
                for x in 0..f.Width as usize {
                    let at = y * pitch + x * 4;
                    let w = u32::from_le_bytes(rows[at..at + 4].try_into().unwrap_or([0; 4]));
                    *depths.entry(w & 0xff_ffff).or_default() += 1;
                    *tops.entry(w >> 24).or_default() += 1;
                }
            }
            let most = |m: std::collections::HashMap<u32, u32>| {
                let mut v: Vec<(u32, u32)> = m.into_iter().collect();
                v.sort_by_key(|e| std::cmp::Reverse(e.1));
                (v.len(), v.into_iter().take(12).collect::<Vec<_>>())
            };
            tracing::info!(?resource, depths = ?most(depths), top_bytes = ?most(tops), "24-bit depth plane values (value, texels)");
        }
        if let Some(rgba) = to_rgba(f.Format.0 as u32, f.Width as usize, f.Height as usize, pitch, rows) {
            save_as(&name, f.Width, f.Height, f.Width as usize * 4, false, &rgba);
        } else {
            tracing::info!(format = f.Format.0, ?resource, "target not dumped: format");
        }
        buffer.Unmap(0, None);
    }
}

/// Logs which values a stencil plane read back by [`read_back_of`] holds
/// (the most common first), how many texels have each of its bits, and the
/// box of the texels with bit 3 (0x08).
fn stencil_values(
    buffer: &ID3D12Resource,
    footprint: &D3D12_PLACED_SUBRESOURCE_FOOTPRINT,
    frame: u64,
    resource: crate::object::This,
) {
    let f = footprint.Footprint;
    let (w, h, pitch) = (f.Width as usize, f.Height as usize, f.RowPitch as usize);
    let mut data = std::ptr::null_mut();
    // SAFETY: the copy finished; the mapping spans the footprint's rows of
    // one byte a texel, the last row without its padding.
    unsafe {
        if h == 0 || w == 0 || buffer.Map(0, None, Some(&mut data)).is_err() {
            return;
        }
        if data.is_null() {
            buffer.Unmap(0, None);
            return;
        }
        let rows = std::slice::from_raw_parts(data.cast::<u8>(), pitch * (h - 1) + w);
        if target_triggered(frame)
            && target_filter() == Some((w as u64, h as u32, 44))
            && let Some(folder) = folder()
        {
            let mut packed = Vec::with_capacity(w * h);
            for y in 0..h {
                packed.extend_from_slice(&rows[y * pitch..y * pitch + w]);
            }
            let name = format!("frame-{frame}-{resource:?}-{w}x{h}.stencil8");
            if let Err(error) = std::fs::write(folder.join(name), packed) {
                tracing::warn!(%error, ?resource, frame, "could not save filtered stencil plane");
            }
        }
        let mut values = [0u32; 256];
        let mut bits = [0u32; 8];
        // Left, top, right, bottom of the texels with bit 3.
        let mut inside = [u32::MAX, u32::MAX, 0, 0];
        for y in 0..h {
            for (x, &v) in rows[y * pitch..y * pitch + w].iter().enumerate() {
                values[usize::from(v)] += 1;
                for (bit, count) in bits.iter_mut().enumerate() {
                    *count += u32::from(v >> bit & 1);
                }
                if v & 8 != 0 {
                    inside = [
                        inside[0].min(x as u32),
                        inside[1].min(y as u32),
                        inside[2].max(x as u32),
                        inside[3].max(y as u32),
                    ];
                }
            }
        }
        let mut most: Vec<(usize, u32)> = values
            .iter()
            .copied()
            .enumerate()
            .filter(|v| v.1 != 0)
            .collect();
        most.sort_by_key(|v| std::cmp::Reverse(v.1));
        most.truncate(16);
        tracing::info!(
            frame,
            ?resource,
            width = w,
            height = h,
            values = ?most,
            texels_with_bit = ?bits,
            bit3_box = ?inside,
            "stencil plane values (value, texels)"
        );
        buffer.Unmap(0, None);
    }
}

fn half(h: u16) -> f32 {
    let (sign, exp, man) = ((h >> 15) as u32, ((h >> 10) & 0x1f) as i32, (h & 0x3ff) as f32);
    let v = match exp {
        0 => man * 2f32.powi(-24),
        31 => f32::INFINITY,
        e => (1.0 + man / 1024.0) * 2f32.powi(e - 15),
    };
    if sign == 1 { -v } else { v }
}

/// A float packed in `bits` with a 5-bit exponent and `man` mantissa bits
/// (the 11- and 10-bit floats of R11G11B10).
fn small_float(bits: u32, man: u32) -> f32 {
    let (exp, m) = ((bits >> man) & 0x1f, (bits & ((1 << man) - 1)) as f32);
    match exp {
        0 => m / (1 << man) as f32 * 2f32.powi(-14),
        31 => f32::INFINITY,
        e => (1.0 + m / (1 << man) as f32) * 2f32.powi(e as i32 - 15),
    }
}

/// Rows of a host format as 8-bit RGBA: 8-bit color as is, everything else
/// as channel values scaled so the largest finite one is white (single
/// channels: lowest black, highest white, as grey). `None` for formats not
/// handled.
fn to_rgba(format: u32, w: usize, h: usize, pitch: usize, rows: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(w * h * 4);
    let px = |x: usize, y: usize, n: usize| &rows[y * pitch + x * n..][..n];
    let u16_at = |b: &[u8], i: usize| u16::from_le_bytes([b[2 * i], b[2 * i + 1]]);
    let u32_at = |b: &[u8], i: usize| u32::from_le_bytes(b[4 * i..4 * i + 4].try_into().unwrap_or([0; 4]));
    // Channel values as floats, then scaled.
    type Decode = Box<dyn Fn(&[u8]) -> [f32; 3]>;
    let (n, decode): (usize, Decode) = match format {
        27..=32 => {
            for y in 0..h {
                for x in 0..w {
                    let p = px(x, y, 4);
                    out.extend([p[0], p[1], p[2], 255]);
                }
            }
            return Some(out);
        }
        // B8G8R8A8 and B8G8R8X8 (89 is R10G10B10_XR_BIAS_A2, below).
        87 | 88 | 90..=93 => {
            for y in 0..h {
                for x in 0..w {
                    let p = px(x, y, 4);
                    out.extend([p[2], p[1], p[0], 255]);
                }
            }
            return Some(out);
        }
        23..=25 | 89 => (4, Box::new(move |b| {
            let v = u32_at(b, 0);
            [(v & 0x3ff) as f32, (v >> 10 & 0x3ff) as f32, (v >> 20 & 0x3ff) as f32]
        })),
        26 => (4, Box::new(move |b| {
            let v = u32_at(b, 0);
            [small_float(v & 0x7ff, 6), small_float(v >> 11 & 0x7ff, 6), small_float(v >> 22, 5)]
        })),
        9..=10 => (8, Box::new(move |b| [half(u16_at(b, 0)), half(u16_at(b, 1)), half(u16_at(b, 2))])),
        11..=14 => (8, Box::new(move |b| [0, 1, 2].map(|i| f32::from(u16_at(b, i))))),
        33..=34 => (4, Box::new(move |b| [half(u16_at(b, 0)), half(u16_at(b, 1)), 0.0])),
        1..=2 => (16, Box::new(move |b| {
            [0, 1, 2].map(|i| f32::from_bits(u32_at(b, i)))
        })),
        15..=16 => (8, Box::new(move |b| [f32::from_bits(u32_at(b, 0)), f32::from_bits(u32_at(b, 1)), 0.0])),
        35..=38 => (4, Box::new(move |b| [f32::from(u16_at(b, 0)), f32::from(u16_at(b, 1)), 0.0])),
        48..=52 => (2, Box::new(move |b| [f32::from(b[0]), f32::from(b[1]), 0.0])),
        // Single channels (and depth planes): shown as grey.
        39..=43 => (4, Box::new(move |b| [f32::from_bits(u32_at(b, 0)); 3])),
        19..=22 => (8, Box::new(move |b| [f32::from_bits(u32_at(b, 0)); 3])),
        44..=47 => (4, Box::new(move |b| [(u32_at(b, 0) & 0xff_ffff) as f32; 3])),
        53..=54 => (2, Box::new(move |b| [half(u16_at(b, 0)); 3])),
        55..=59 => (2, Box::new(move |b| [f32::from(u16_at(b, 0)); 3])),
        60..=65 => (1, Box::new(move |b| [f32::from(b[0]); 3])),
        _ => return None,
    };
    let values: Vec<[f32; 3]> = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| decode(px(x, y, n)))
        .collect();
    let grey = matches!(format, 19..=22 | 39..=47 | 53..=65);
    let finite = values.iter().flatten().copied().filter(|v| v.is_finite());
    let (low, high) = if grey {
        finite.fold((f32::MAX, f32::MIN), |(l, h), v| (l.min(v), h.max(v)))
    } else {
        (0.0, finite.fold(0.0f32, f32::max))
    };
    let range = (high - low).max(1e-20);
    // How much of the target holds anything: a lit scene and one bright
    // lamp on black have the same highest value.
    let above = values.iter().filter(|v| v.iter().any(|c| c.is_finite() && *c > low)).count();
    let nonzero_percent = above as f32 * 100.0 / values.len().max(1) as f32;
    tracing::info!(format, low, high, nonzero_percent, "target values");
    // Small float colour targets (the 1x1 luminance and exposure targets):
    // every texel's four channels as numbers. The picture has no alpha and
    // eight bits a channel.
    if matches!(format, 1..=2 | 9..=10) && w * h <= 16 {
        for y in 0..h {
            for x in 0..w {
                let b = px(x, y, n);
                let texel: [f32; 4] = if n == 16 {
                    [0, 1, 2, 3].map(|i| f32::from_bits(u32_at(b, i)))
                } else {
                    [0, 1, 2, 3].map(|i| half(u16_at(b, i)))
                };
                tracing::info!(format, x, y, ?texel, "target texel");
            }
        }
    }
    // R32_UINT targets hold packed light (the title reads them back as
    // R9G9B9E5): as floats their low, high and share above the lowest say
    // nothing. How many texels hold any bit, and the highest channel value
    // of the packed reading.
    if format == 42 {
        let (mut set, mut packed_high) = (0usize, 0f32);
        for y in 0..h {
            for x in 0..w {
                let v = u32_at(px(x, y, 4), 0);
                set += usize::from(v != 0);
                let scale = 2f32.powi((v >> 27) as i32 - 24);
                for k in 0..3 {
                    packed_high = packed_high.max((v >> (9 * k) & 0x1ff) as f32 * scale);
                }
            }
        }
        let nonzero_bits_percent = set as f32 * 100.0 / (w * h).max(1) as f32;
        tracing::info!(format, nonzero_bits_percent, packed_high, "target values as packed light");
        // The same words as plain numbers, by class. Tables of indices and
        // masks say nothing as floats or as packed light: in the title's
        // shadow-mask table 0 is a block in full shadow, a word up to 255
        // one value for the block, above that a block of the atlas, and all
        // ones a texel never written.
        let mut classes = [0usize; 6];
        let mut highest_below_ones = 0u32;
        for y in 0..h {
            for x in 0..w {
                let v = u32_at(px(x, y, 4), 0);
                classes[match v {
                    0 => 0,
                    1..=15 => 1,
                    16..=255 => 2,
                    256..=0x00ff_ffff => 3,
                    u32::MAX => 5,
                    _ => 4,
                }] += 1;
                if v != u32::MAX {
                    highest_below_ones = highest_below_ones.max(v);
                }
            }
        }
        tracing::info!(
            format,
            width = w,
            height = h,
            zero = classes[0],
            one_to_15 = classes[1],
            to_255 = classes[2],
            to_24_bits = classes[3],
            larger = classes[4],
            all_ones = classes[5],
            highest_below_ones,
            "target values as words"
        );
    }
    // Float colours (scene light) go through a cube root: scaled linearly,
    // a night scene under one lamp of 50 units came out all black.
    let curved = matches!(format, 1..=2 | 9..=10 | 26);
    for v in values {
        let c = v.map(|c| {
            let t = ((c - low) / range).clamp(0.0, 1.0);
            ((if curved { t.cbrt() } else { t }) * 255.0) as u8
        });
        out.extend([c[0], c[1], c[2], 255]);
    }
    Some(out)
}

/// Pixels per side of the grid [`probe`] reads.
const GRID: u32 = 4;
/// Bytes between the grid's pixels in the readback buffer (placement
/// alignment).
const SLOT: u64 = 512;

/// Records copies of a grid of pixels of `texture` (8-bit color, in the
/// copy-source state) into a readback buffer, to tell black frames.
pub(crate) fn probe(
    device: &ID3D12Device,
    list: &ID3D12GraphicsCommandList,
    texture: &ID3D12Resource,
) -> Option<ID3D12Resource> {
    // SAFETY: a live resource.
    let d = unsafe { texture.GetDesc() };
    if !matches!(d.Format.0, 27..=29 | 87 | 90 | 91) {
        return None;
    }
    let desc = D3D12_RESOURCE_DESC {
        Dimension: D3D12_RESOURCE_DIMENSION_BUFFER,
        Width: SLOT * u64::from(GRID * GRID),
        Height: 1,
        DepthOrArraySize: 1,
        MipLevels: 1,
        SampleDesc: DXGI_SAMPLE_DESC {
            Count: 1,
            Quality: 0,
        },
        Layout: D3D12_TEXTURE_LAYOUT_ROW_MAJOR,
        ..Default::default()
    };
    let heap = D3D12_HEAP_PROPERTIES {
        Type: D3D12_HEAP_TYPE_READBACK,
        ..Default::default()
    };
    let mut buffer: Option<ID3D12Resource> = None;
    // SAFETY: plain creation; an open list; locations naming live resources.
    unsafe {
        device
            .CreateCommittedResource(
                &heap,
                D3D12_HEAP_FLAG_NONE,
                &desc,
                D3D12_RESOURCE_STATE_COPY_DEST,
                None,
                &mut buffer,
            )
            .ok()?;
        let buffer = buffer?;
        for i in 0..GRID * GRID {
            let (x, y) = (
                (2 * (i % GRID) + 1) * d.Width as u32 / (2 * GRID),
                (2 * (i / GRID) + 1) * d.Height / (2 * GRID),
            );
            let to = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(&buffer),
                Type: D3D12_TEXTURE_COPY_TYPE_PLACED_FOOTPRINT,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    PlacedFootprint: D3D12_PLACED_SUBRESOURCE_FOOTPRINT {
                        Offset: SLOT * u64::from(i),
                        Footprint: D3D12_SUBRESOURCE_FOOTPRINT {
                            Format: d.Format,
                            Width: 1,
                            Height: 1,
                            Depth: 1,
                            RowPitch: 256,
                        },
                    },
                },
            };
            let from = D3D12_TEXTURE_COPY_LOCATION {
                pResource: std::mem::transmute_copy(texture),
                Type: D3D12_TEXTURE_COPY_TYPE_SUBRESOURCE_INDEX,
                Anonymous: D3D12_TEXTURE_COPY_LOCATION_0 {
                    SubresourceIndex: 0,
                },
            };
            let pixel = D3D12_BOX {
                left: x,
                top: y,
                front: 0,
                right: x + 1,
                bottom: y + 1,
                back: 1,
            };
            list.CopyTextureRegion(&to, 0, 0, 0, &from, Some(&pixel));
        }
        Some(buffer)
    }
}

/// Whether every pixel [`probe`] read is (near) black.
pub(crate) fn black(buffer: &ID3D12Resource) -> bool {
    let mut data = std::ptr::null_mut();
    // SAFETY: the copies finished (every submission is waited for).
    unsafe {
        if buffer.Map(0, None, Some(&mut data)).is_err() {
            return false;
        }
        let bytes =
            std::slice::from_raw_parts(data.cast::<u8>(), (SLOT * u64::from(GRID * GRID)) as usize);
        let level = bytes
            .chunks(SLOT as usize)
            .flat_map(|pixel| pixel[..3].iter().copied())
            .max()
            .unwrap_or(0);
        buffer.Unmap(0, None);
        let mut levels = LEVELS.lock().unwrap_or_else(|e| e.into_inner());
        if levels.len() == 12 {
            levels.pop_front();
        }
        levels.push_back(level);
        level < 8
    }
}

/// The brightest probed channel of the last frames, oldest first: a fade
/// darkens over several, a glitch drops at once.
static LEVELS: std::sync::Mutex<std::collections::VecDeque<u8>> =
    std::sync::Mutex::new(std::collections::VecDeque::new());

pub(crate) fn recent_levels() -> Vec<u8> {
    let levels = LEVELS.lock().unwrap_or_else(|e| e.into_inner());
    levels.iter().copied().collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn colour_rect_requires_four_in_bounds_ordered_edges() {
        use super::parse_colour_rect;

        assert_eq!(parse_colour_rect("480, 200, 930, 480"), Some([480, 200, 930, 480]));
        assert_eq!(parse_colour_rect("0,0,1280,720"), Some([0, 0, 1280, 720]));
        for invalid in ["", "0,0,1280", "0,0,1280,720,", "0,0,1281,720", "0,0,1,721", "12,2,12,3", "4,7,10,6"] {
            assert_eq!(parse_colour_rect(invalid), None, "{invalid}");
        }
    }

    #[test]
    fn crc_matches_the_png_check_value() {
        assert_eq!(super::crc32(b"IEND"), 0xae42_6082);
    }

    /// R16G16B16A16_UNORM is integers, not half floats; 89 is 10:10:10:2,
    /// not B8G8R8A8.
    #[test]
    fn unorm16_and_xr_bias_targets_decode_as_their_formats() {
        // Red 0x8000 (a half-float -0), green 0x4000, blue 0.
        let unorm16 = [0x00, 0x80, 0x00, 0x40, 0, 0, 0xff, 0xff];
        assert_eq!(super::to_rgba(11, 1, 1, 8, &unorm16), Some(vec![255, 127, 0, 255]));
        // Red 0x3ff, green 0x1ff, blue 0, alpha 3.
        let xr = (0x3ffu32 | 0x1ff << 10 | 3 << 30).to_le_bytes();
        assert_eq!(super::to_rgba(89, 1, 1, 4, &xr), Some(vec![255, 127, 0, 255]));
        // B8G8R8A8 still swaps to RGBA.
        assert_eq!(super::to_rgba(87, 1, 1, 4, &[1, 2, 3, 4]), Some(vec![3, 2, 1, 255]));
    }
}
