# hazard3-l9110-motor

[![Crates.io](https://img.shields.io/crates/v/hazard3-l9110-motor.svg)](https://crates.io/crates/hazard3-l9110-motor)
[![Documentation](https://img.shields.io/docsrs/hazard3-l9110-motor/latest.svg)](https://docs.rs/hazard3-l9110-motor)
[![License](https://img.shields.io/crates/l/hazard3-l9110-motor.svg)](LICENSE)

**A `no_std` asynchronous driver for controlling DC motors through the L9110 H-bridge.**

Designed for embedded RP2040 and RP2350 targets, this driver supports both the upstream Embassy RP HAL and the Hazard3 RP HAL. It provides precise speed and bidirectional control for small motors and fans without dynamic allocation or unsafe code.

---

## Features

- **Precise hardware control**: Direct use of native PWM peripherals for linear speed adjustment.
- **Bidirectional operation**: Forward, reverse, stop, and passive braking.
- **No allocation or unsafe code**: Suitable for resource-constrained embedded systems.
- **Dual HAL support**: Choose the upstream `embassy-rp` HAL or the `hazard3-rp` HAL.

---

## Hardware configuration (RP2350 / Pico 2 example)

The L9110 module requires two PWM control pins. For the best stability, use two outputs configured to avoid PWM slice conflicts.

| L9110 pin | Pico 2 pin | Function |
| :--- | :--- | :--- |
| **IA** | **GP20** (Slice 2, channel A) | Speed control / direction A |
| **IB** | **GP21** (Slice 2, channel B) | Speed control / direction B |
| **VCC** | **VBUS (5V)** or **3.3V** | Motor power supply |
| **GND** | **GND** | Common ground, connected to the Pico |

---

## Usage example

Add this to your application:

```rust
use hazard3_l9110_motor::{L9110Motor, Direction};
use hazard3_rp::pwm::{Config as PwmConfig, Pwm};

#[embassy_executor::main]
async fn main(spawner: Spawner) {
    let p = embassy_rp::init(Default::default());

    // 1. Initialize the PWM configuration.
    let mut pwm_config = PwmConfig::default();
    pwm_config.top = 0xFFFF; // Maximum 16-bit resolution

    // 2. Initialize the two RP2350 PWM channels.
    let pwm_ia = Pwm::new_output_a(p.PWM_SLICE2, p.PIN_20, pwm_config.clone());
    let pwm_ib = Pwm::new_output_b(p.PWM_SLICE2, p.PIN_21, pwm_config);

    // 3. Create the motor driver.
    let mut motor = L9110Motor::new(pwm_ia, pwm_ib, 0xFFFF);

    loop {
        // Run forward at 75% speed for 2 seconds.
        motor.set_speed(0.75, Direction::Forward).unwrap();
        embassy_time::Timer::after_secs(2).await;

        // Stop and brake for 1 second.
        motor.stop();
        embassy_time::Timer::after_secs(1).await;

        // Run in reverse at 50% speed for 2 seconds.
        motor.set_speed(0.50, Direction::Reverse).unwrap();
        embassy_time::Timer::after_secs(2).await;
    }
}
```
---

## Quick start (Cargo.toml)

To use this driver in your application, configure your `Cargo.toml` as follows.

### Hazard3 RP HAL

```toml
[dependencies]
hazard3-rp = { version = "0.2" }
hazard3-l9110-motor = { version = "0.2", default-features = false, features = ["hal-hazard3", "rp235xa"] }
defmt = { version = "1.0", optional = true }

```

### Upstream Embassy RP HAL

```toml
[dependencies]
embassy-rp = { version = "0.10" }
hazard3-l9110-motor = { version = "0.2", default-features = false, features = ["hal-upstream", "rp235xa"] }
defmt = { version = "1.0", optional = true }
```

Only one HAL feature should be enabled: `hal-hazard3` or `hal-upstream`.

---

# License

MIT OR Apache-2.0 — Copyright (C) 2026 Jorge Andre Castro.