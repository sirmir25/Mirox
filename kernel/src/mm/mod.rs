pub mod frame;
pub mod heap;

use boot_api::BootInfo;

const HEAP_FRAMES: usize = 512; // 2 MiB kernel heap

pub fn init(info: &BootInfo) {
    frame::init(info);

    let heap_phys = frame::FRAME_ALLOC
        .lock()
        .alloc_contiguous(HEAP_FRAMES)
        .expect("mm: not enough contiguous RAM for initial heap");

    unsafe {
        heap::init(heap_phys as usize, HEAP_FRAMES * 4096);
    }

    let free = frame::FRAME_ALLOC.lock().free_frames();
    crate::kprintln!("MM: heap @ {:#010x}  size={}K  frames_free={}  (~{} MiB)",
        heap_phys,
        (HEAP_FRAMES * 4096) / 1024,
        free,
        free * 4096 / (1024 * 1024));
}
