// Copyright (C) 2026 Jorge Andre Castro

//! # hazard3-l9110-motor
//!
//! A `no_std` asynchronous driver for the L9110 dual H-bridge motor controller.
//! It supports bidirectional control of DC motors and fans on RP2040 and RP2350
//! targets through either the upstream Embassy HAL or the Hazard3 RP HAL.

#![no_std]
#![forbid(unsafe_code)]

pub mod error;

use error::MotorError;

#[cfg(all(feature = "hal-hazard3", feature = "hal-upstream"))]
compile_error!("Features `hal-hazard3` and `hal-upstream` are mutually exclusive.");

#[cfg(feature = "hal-hazard3")]
use hazard3_rp_backend::pwm::{Config as PwmConfig, Pwm};

#[cfg(feature = "hal-upstream")]
use embassy_rp::pwm::{Config as PwmConfig, Pwm};

/// The physical direction of rotation for a connected motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum Direction {
    /// Forward direction (IA receives PWM and IB is held low).
    Forward,
    /// Reverse direction (IB receives PWM and IA is held low).
    Reverse,
}

/// Hardware controller for an L9110 chip using two PWM outputs.
pub struct L9110Motor<'d> {
    pwm_ia: Pwm<'d>,
    pwm_ib: Pwm<'d>,
    max_top: u16,
}

impl<'d> L9110Motor<'d> {
    /// Creates a new L9110 motor controller.
    ///
    /// # Parameters
    /// * `pwm_ia` - PWM peripheral configured for the IA control pin.
    /// * `pwm_ib` - PWM peripheral configured for the IB control pin.
    /// * `max_top` - Maximum PWM counter resolution (`top` in the PWM config).
    ///
    /// For safety, the motor is stopped immediately by this constructor.
    pub fn new(pwm_ia: Pwm<'d>, pwm_ib: Pwm<'d>, max_top: u16) -> Self {
        let mut motor = Self {
            pwm_ia,
            pwm_ib,
            max_top,
        };
        motor.stop();
        motor
    }

    /// Dynamically adjusts motor speed and direction.
    ///
    /// # Parameters
    /// * `speed` - A value from `0.0` (0% power) to `1.0` (100% power).
    /// * `dir` - Desired direction (`Direction::Forward` or `Direction::Reverse`).
    ///
    /// # Errors
    /// Returns `Err(MotorError::InvalidSpeed)` when speed is outside `[0.0, 1.0]`.
    pub fn set_speed(&mut self, speed: f32, dir: Direction) -> Result<(), MotorError> {
        if !(0.0..=1.0).contains(&speed) {
            return Err(MotorError::InvalidSpeed);
        }

        // Convert the normalized speed to the configured hardware resolution.
        let duty = (speed * self.max_top as f32) as u16;

        // Configure the active pin to generate the PWM signal.
        let mut config_active = PwmConfig::default();
        config_active.top = self.max_top;
        config_active.compare_a = duty;
        config_active.compare_b = duty;

        // Configure the passive pin to remain continuously low.
        let mut config_passive = PwmConfig::default();
        config_passive.top = self.max_top;
        config_passive.compare_a = 0;
        config_passive.compare_b = 0;

        match dir {
            Direction::Forward => {
                // For forward motion, hold IB low and drive IA with PWM.
                self.pwm_ib.set_config(&config_passive);
                self.pwm_ia.set_config(&config_active);
            }
            Direction::Reverse => {
                // For reverse motion, hold IA low and drive IB with PWM.
                self.pwm_ia.set_config(&config_passive);
                self.pwm_ib.set_config(&config_active);
            }
        }

        Ok(())
    }

    /// Immediately cuts motor power.
    ///
    /// Both IA and IB are held low, which applies passive electronic braking.
    pub fn stop(&mut self) {
        let mut config_stop = PwmConfig::default();
        config_stop.top = self.max_top;
        config_stop.compare_a = 0;
        config_stop.compare_b = 0;

        self.pwm_ia.set_config(&config_stop);
        self.pwm_ib.set_config(&config_stop);
    }
}
