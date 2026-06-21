use boot_api::{BootInfo, MemoryKind};
use spin::Mutex;

const PAGE_SIZE: usize = 4096;

// 4 GiB address space → 1 M frames → 16 384 u64 words = 128 KiB bitmap
const MAX_FRAMES: usize = (4 * 1024 * 1024 * 1024) / PAGE_SIZE;
const BITMAP_WORDS: usize = MAX_FRAMES / 64;

pub struct FrameAllocator {
    bitmap: [u64; BITMAP_WORDS], // bit=0 → free, bit=1 → used
    free: usize,
}

impl FrameAllocator {
    pub const fn new() -> Self {
        // Start with every frame "used"; init() frees the usable ones.
        Self { bitmap: [!0u64; BITMAP_WORDS], free: 0 }
    }

    #[inline]
    fn is_free(&self, frame: usize) -> bool {
        frame < MAX_FRAMES && (self.bitmap[frame / 64] >> (frame % 64)) & 1 == 0
    }

    #[inline]
    fn mark_free(&mut self, frame: usize) {
        if frame < MAX_FRAMES {
            self.bitmap[frame / 64] &= !(1u64 << (frame % 64));
        }
    }

    #[inline]
    fn mark_used(&mut self, frame: usize) {
        if frame < MAX_FRAMES {
            self.bitmap[frame / 64] |= 1u64 << (frame % 64);
        }
    }

    pub fn init(&mut self, info: &BootInfo) {
        for i in 0..info.mem_region_len as usize {
            let r = &info.mem_regions[i];
            if r.kind != MemoryKind::Usable {
                continue;
            }
            // Round start up and end down to page boundaries.
            let start = ((r.base as usize) + PAGE_SIZE - 1) / PAGE_SIZE;
            let end   = ((r.base as usize) + (r.length as usize)) / PAGE_SIZE;
            for frame in start..end.min(MAX_FRAMES) {
                self.mark_free(frame);
                self.free += 1;
            }
        }
    }

    /// Allocate one physical frame.  Returns physical address.
    pub fn alloc_frame(&mut self) -> Option<u64> {
        for wi in 0..BITMAP_WORDS {
            let word = self.bitmap[wi];
            if word != !0u64 {
                // trailing_ones() gives the index of the first 0-bit (free frame).
                let bit = word.trailing_ones() as usize;
                let frame = wi * 64 + bit;
                self.mark_used(frame);
                self.free = self.free.saturating_sub(1);
                return Some((frame * PAGE_SIZE) as u64);
            }
        }
        None
    }

    /// Release one physical frame back to the allocator.
    pub fn free_frame(&mut self, phys: u64) {
        let frame = phys as usize / PAGE_SIZE;
        if frame < MAX_FRAMES && !self.is_free(frame) {
            self.mark_free(frame);
            self.free += 1;
        }
    }

    /// Allocate `count` consecutive frames.  Returns the base physical address.
    pub fn alloc_contiguous(&mut self, count: usize) -> Option<u64> {
        let mut run_start = 0usize;
        let mut run_len   = 0usize;

        for frame in 0..MAX_FRAMES {
            if self.is_free(frame) {
                if run_len == 0 { run_start = frame; }
                run_len += 1;
                if run_len >= count {
                    for f in run_start..run_start + count {
                        self.mark_used(f);
                        self.free = self.free.saturating_sub(1);
                    }
                    return Some((run_start * PAGE_SIZE) as u64);
                }
            } else {
                run_len = 0;
            }
        }
        None
    }

    pub fn free_frames(&self)  -> usize { self.free }
}

pub static FRAME_ALLOC: Mutex<FrameAllocator> = Mutex::new(FrameAllocator::new());

pub fn init(info: &BootInfo) {
    FRAME_ALLOC.lock().init(info);
}
