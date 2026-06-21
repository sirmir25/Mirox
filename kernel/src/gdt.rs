use spin::Once;
use x86_64::instructions::segmentation::{Segment, CS, DS, ES, SS};
use x86_64::structures::gdt::{Descriptor, GlobalDescriptorTable, SegmentSelector};

struct GdtInfo {
    table: GlobalDescriptorTable,
    code:  SegmentSelector,
    data:  SegmentSelector,
}

static GDT: Once<GdtInfo> = Once::new();

pub fn init() {
    let info = GDT.call_once(|| {
        let mut table = GlobalDescriptorTable::new();
        let code = table.add_entry(Descriptor::kernel_code_segment());
        let data = table.add_entry(Descriptor::kernel_data_segment());
        GdtInfo { table, code, data }
    });

    info.table.load();
    unsafe {
        CS::set_reg(info.code);
        SS::set_reg(info.data);
        DS::set_reg(SegmentSelector(0));
        ES::set_reg(SegmentSelector(0));
    }
}
