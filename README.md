# FreeRTOS in Rust for RP2350 (Pico2)  

An example project demonstrating integration with Rust for the RP2350 microcontroller.
<!-- in RISC-V or ARM or both? --> 

This example starts a FreeRTOS task to call a function in Rust and display the results in C.

This example uses a `pico-sdk first` approach, meaning the main application including the startup is driven by the pico-sdk which then hands over the execution to the rust call by calling the main library function `rust_lib_main()`.

## Setup

<!--
First, install the ESP-IDF SDK as shown in the [Get Started](https://docs.espressif.com/projects/esp-idf/en/latest/esp32/get-started/index.html) guides. For best support of the ESP32-C3, install the SDK from the master branch.

```
docker run -it espressif/idf-rust-examples
```

Then follow instructions displayed on the screen.

### ESP32-C3

Install the RISCV target for Rust:

```sh
rustup target add riscv32i-unknown-none-elf
```

-->

## Configure


```sh
mkdir build
cd build
cmake .. 
```


## Build

Build the project by running:

```sh
cmake --build .
```

or alternatively (assuming the default generator `Unix Makefiles`):

```sh
make
```

This also runs Cargo internally, building a static library out of Rust code.

## Flash

Flash the compiled binary via *picotool* by running:

```sh
cmake --build . -t run
```

or alternatively (assuming the default generator `Unix Makefiles`):

```sh
make run
```

## Monitor


<!--
Connect to the UART over USB port to monitor the application console:

```sh
idf.py -p /dev/cu.SLABtoUART monitor
```

To exit the monitor, press `Ctrl-]`.

-->

