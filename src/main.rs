// src/main.rs

#![no_std] // não vincule a biblioteca padrão do Rust
#![no_main] // desativar todos os pontos de entrada no nível Rust

use core::panic::PanicInfo;

mod vga_buffer;

#[unsafe(no_mangle)] // não altere (mangle) o nome desta função
// essa função é o ponto de entrada, já que o vinculador procura uma função
// denominado `_start` por padrão
pub extern "C" fn _start() -> ! {
    println!("Hello World{}", "!");
    panic!("Some panic message");
    loop {}
}

/// This function is called on panic.
#[panic_handler]
fn panic(info: &PanicInfo) -> ! {
    println!("{}", info);
    loop {}
}