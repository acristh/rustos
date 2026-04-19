// src/main.rs

#![no_std] // não vincule a biblioteca padrão do Rust
#![no_main] // desativar todos os pontos de entrada no nível Rust

use core::panic::PanicInfo;

/// Esta função é chamada em caso de pânico.
#[panic_handler]
fn panic(_info: &PanicInfo) -> ! {
    loop {}
}

#[unsafe(no_mangle)] // não altere (mangle) o nome desta função
// essa função é o ponto de entrada, já que o vinculador procura uma função
// denominado `_start` por padrão
pub extern "C" fn _start() -> ! {
    vga_buffer::print_something();
    loop {}
}

mod vga_buffer;