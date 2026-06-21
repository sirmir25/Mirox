use spin::Once;
use x86_64::registers::control::Cr2;
use x86_64::structures::idt::{InterruptDescriptorTable, InterruptStackFrame, PageFaultErrorCode};

static IDT: Once<InterruptDescriptorTable> = Once::new();

pub fn init() {
    let idt = IDT.call_once(|| {
        let mut idt = InterruptDescriptorTable::new();
        idt.divide_error.set_handler_fn(divide_error);
        idt.debug.set_handler_fn(debug_handler);
        idt.breakpoint.set_handler_fn(breakpoint_handler);
        idt.invalid_opcode.set_handler_fn(invalid_opcode);
        idt.general_protection_fault.set_handler_fn(gpf_handler);
        idt.page_fault.set_handler_fn(page_fault_handler);
        idt.double_fault.set_handler_fn(double_fault_handler);
        idt
    });
    idt.load();
}

extern "x86-interrupt" fn divide_error(frame: InterruptStackFrame) {
    crate::kprintln!("\nEXCEPTION: divide error\n{:#?}", frame);
    halt();
}

extern "x86-interrupt" fn debug_handler(frame: InterruptStackFrame) {
    crate::kprintln!("\nEXCEPTION: debug\n{:#?}", frame);
}

extern "x86-interrupt" fn breakpoint_handler(frame: InterruptStackFrame) {
    crate::kprintln!("\nEXCEPTION: breakpoint (int3)\n{:#?}", frame);
}

extern "x86-interrupt" fn invalid_opcode(frame: InterruptStackFrame) {
    crate::kprintln!("\nEXCEPTION: invalid opcode\n{:#?}", frame);
    halt();
}

extern "x86-interrupt" fn gpf_handler(frame: InterruptStackFrame, code: u64) {
    crate::kprintln!("\nEXCEPTION: general protection fault (code={:#x})\n{:#?}", code, frame);
    halt();
}

extern "x86-interrupt" fn page_fault_handler(
    frame: InterruptStackFrame,
    code: PageFaultErrorCode,
) {
    crate::kprintln!(
        "\nEXCEPTION: page fault  addr={:#x}  code={:?}\n{:#?}",
        Cr2::read_raw(), code, frame,
    );
    halt();
}

extern "x86-interrupt" fn double_fault_handler(frame: InterruptStackFrame, _code: u64) -> ! {
    crate::kprintln!("\nEXCEPTION: DOUBLE FAULT\n{:#?}", frame);
    loop { x86_64::instructions::hlt(); }
}

fn halt() -> ! {
    loop { x86_64::instructions::hlt(); }
}
