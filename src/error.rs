// Copyright (C) 2026 Jorge Andre Castro

//! # L9110 Driver Errors
//!
//! This module defines errors specific to invalid motor configurations and
//! operations.

/// Errors that may occur when controlling an L9110 motor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[cfg_attr(feature = "defmt", derive(defmt::Format))]
pub enum MotorError {
    /// The supplied speed is invalid. It must be between 0.0 (stopped) and
    /// 1.0 (maximum) inclusive.
    InvalidSpeed,
}
