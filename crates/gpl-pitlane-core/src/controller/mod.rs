//! Controller compatibility — optimal `player.ini` presets for modern pads & wheels.
//!
//! GPL uses **`DirectInput`** (max 2 devices, `joy.cpl` order matters). This module
//! is platform-agnostic: it does not touch Win32 HID, it only computes the INI
//! values that `player.ini.md` and `docs/controller-settings.md` document.
//! Actual OS enumeration / BT pairing is handled by the `controller-compatibility`
//! agent outside core. All edits must backup and never silently overwrite user bindings.

use std::collections::HashMap;

/// Logical controller type Pitlane knows how to configure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ControllerKind {
    XboxSeriesX,
    DualSense,
    DualShock4,
    LogitechG29,
    LogitechG923,
    LogitechG920,
    ThrustmasterT300,
    ThrustmasterT500,
    ThrustmasterTx,
    ThrustmasterT150,
    FanatecCsl,
    FanatecDd,
    Moza,
    Simucube,
    GenericWheel,
    GenericGamepad,
}

/// Connection type influences advice (latency, polling).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ConnectionKind {
    Usb,
    Bluetooth,
    XboxWirelessAdapter,
}

/// How GPL should interpret the pad's axes — avoids combined-Z trigger trap.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AxisLayout {
    /// Gamepad trick: Left Stick Y = throttle/brake, Right Stick X = steering.
    GamepadStickY,
    /// Wheel: separate Y (throttle) + Z/Rz (brake).
    WheelSeparatePedals,
    /// Virtual merged device (vJoy + Gremlin).
    VirtualMerged,
}

/// Optimal preset for a single controller.
#[derive(Debug, Clone)]
pub struct ControllerPreset {
    pub kind: ControllerKind,
    pub display_name: &'static str,
    pub connection: ConnectionKind,
    /// Suggested steering linearity: 0.0 = linear (wheels), ~0.70 = non-linear (pads).
    pub linearity: f32,
    /// Force feedback strength 0–100 (0 = no FFB / pad).
    pub ffb_strength: u8,
    /// Recommended wheel operating range in degrees (None = pad, no wheel range).
    pub operating_range_deg: Option<u16>,
    pub axis_layout: AxisLayout,
    /// Whether vendor panel's "Combined pedals" must be OFF.
    pub requires_separate_pedals: bool,
    /// Human-readable notes shown in GUI.
    pub notes: &'static str,
}

impl ControllerPreset {
    /// INI values to write to `player.ini [ Controls ]`.
    #[must_use]
    pub fn ini_values(&self) -> HashMap<String, String> {
        let mut m = HashMap::new();
        // wheel/pedals device IDs are 1-based controller order; caller fills actual order.
        // We provide sensible defaults (1 / 1-2) — GUI re-confirms via joy.cpl.
        let (wheel, pedals) = match self.kind {
            ControllerKind::FanatecCsl
            | ControllerKind::FanatecDd
            | ControllerKind::GenericWheel => ("1", "2"),
            _ if self.axis_layout == AxisLayout::WheelSeparatePedals => ("1", "2"),
            _ => ("1", "1"),
        };
        m.insert("wheel".to_string(), wheel.to_string());
        m.insert("pedals".to_string(), pedals.to_string());
        m.insert("shifter".to_string(), "0".to_string());
        m.insert(
            "steeringLinearity".to_string(),
            format!("{:.2}", self.linearity),
        );
        m.insert(
            "forceFeedbackStrength".to_string(),
            self.ffb_strength.to_string(),
        );
        m
    }
}

/// Registry of all known-optimal presets (mirrors `docs/controller-settings.md`).
#[must_use]
#[expect(clippy::too_many_lines, reason = "a data table, not logic")]
pub fn all_presets() -> Vec<ControllerPreset> {
    vec![
        ControllerPreset {
            kind: ControllerKind::XboxSeriesX,
            display_name: "Xbox Series X|S (Bluetooth/USB/Adapter)",
            connection: ConnectionKind::Usb,
            linearity: 0.70,
            ffb_strength: 0,
            operating_range_deg: None,
            axis_layout: AxisLayout::GamepadStickY,
            requires_separate_pedals: false,
            notes: "Preferisci USB o Xbox Wireless Adapter per latenza minima (4-10 ms vs 12-20 ms BT). Triggers su Z combinata -> usa Left Stick Y per gas/freno (evita UCR). joy.cpl = Xbox Controller. Aggiorna firmware via Xbox Accessories app.",
        },
        ControllerPreset {
            kind: ControllerKind::DualSense,
            display_name: "PS5 DualSense (USB-C / Bluetooth)",
            connection: ConnectionKind::Usb,
            linearity: 0.70,
            ffb_strength: 0,
            operating_range_deg: None,
            axis_layout: AxisLayout::GamepadStickY,
            requires_separate_pedals: false,
            notes: "GPL vede DualSense via DirectInput senza DS4Windows. Usa USB-C per gare (5-9 ms). Su BT: PS+Create per pairing, disattiva profilo HFP audio mono. DS4Windows+HidHide solo se serve XInput per Game Pass/Epic sullo stesso PC. Stesso layout Stick-Y di Xbox.",
        },
        ControllerPreset {
            kind: ControllerKind::DualShock4,
            display_name: "PS4 DualShock 4 (USB / Bluetooth)",
            connection: ConnectionKind::Usb,
            linearity: 0.70,
            ffb_strength: 0,
            operating_range_deg: None,
            axis_layout: AxisLayout::GamepadStickY,
            requires_separate_pedals: false,
            notes: "Come DualSense: pairing PS+Share, DirectInput nativo. Nessun middleware per GPL standalone.",
        },
        ControllerPreset {
            kind: ControllerKind::LogitechG29,
            display_name: "Logitech G29 (360°)",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 75,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "G HUB: Operating Range 360, centering OFF, damper 0, combined OFF, FFB 85% master. GPL linear, FFB 65-80%. Calibra pedali a fondo una volta.",
        },
        ControllerPreset {
            kind: ControllerKind::LogitechG923,
            display_name: "Logitech G923 (360°, TRUEFORCE)",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 75,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Come G29 ma TRUEFORCE attivo; molla progressiva freno stock va bene per GPL (70-80% prima di bloccaggio).",
        },
        ControllerPreset {
            kind: ControllerKind::LogitechG920,
            display_name: "Logitech G920 (Xbox variant, 360°)",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 75,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Variante Xbox di G29 — stessi settaggi.",
        },
        ControllerPreset {
            kind: ControllerKind::ThrustmasterT300,
            display_name: "Thrustmaster T300 / TX / T-GT (360-540°)",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 70,
            operating_range_deg: Some(540),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Control Panel: 360-540, FFB 75% master, auto-center By game, combined OFF (se manca toggle -> DXTweak2). Frizione 3o asse ignorata da GPL o via vJoy.",
        },
        ControllerPreset {
            kind: ControllerKind::ThrustmasterT150,
            display_name: "Thrustmaster T150 (360°)",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 70,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Entry-level Thrustmaster — stessi fix combined pedals.",
        },
        ControllerPreset {
            kind: ControllerKind::ThrustmasterT500,
            display_name: "Thrustmaster T500 RS",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 70,
            operating_range_deg: Some(540),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Driver legacy — verifica 60 vs 120 Hz polling se presente.",
        },
        ControllerPreset {
            kind: ControllerKind::ThrustmasterTx,
            display_name: "Thrustmaster TX",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 70,
            operating_range_deg: Some(540),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Come T300 (base Xbox).",
        },
        ControllerPreset {
            kind: ControllerKind::FanatecCsl,
            display_name: "Fanatec CSL / ClubSport (SEN 360)",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 60,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Tuning: SEN 360, FF 60, DRI -02, deadzone 0. Se 3 USB (base+pedali V3+shifter) -> vJoy+Gremlin+HidHide obbligatorio (GPL max 2).",
        },
        ControllerPreset {
            kind: ControllerKind::FanatecDd,
            display_name: "Fanatec DD / Podium (SEN 360)",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 60,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Direct Drive: abbassa FFB GPL a 55-65 (coppia alta). Filtri inertia/friction OFF per GPL physics nativo.",
        },
        ControllerPreset {
            kind: ControllerKind::Moza,
            display_name: "Moza R3/R5/R9 / Simagic",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 60,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "DD moderno: SEN 360, deadzone 0, verifica joy.cpl mostri un solo device composito altrimenti mergia.",
        },
        ControllerPreset {
            kind: ControllerKind::Simucube,
            display_name: "Simucube OSW",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 55,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "OSW molto forte — FFB GPL 55, filtra poco. Spesso con pedali separati -> vJoy merge.",
        },
        ControllerPreset {
            kind: ControllerKind::GenericWheel,
            display_name: "Volante generico DirectInput",
            connection: ConnectionKind::Usb,
            linearity: 0.0,
            ffb_strength: 65,
            operating_range_deg: Some(360),
            axis_layout: AxisLayout::WheelSeparatePedals,
            requires_separate_pedals: true,
            notes: "Applica regola d'oro: pedali separati OFF combined, 360, linear, test joy.cpl centro 0 e fine corsa ±100%.",
        },
        ControllerPreset {
            kind: ControllerKind::GenericGamepad,
            display_name: "Gamepad generico DirectInput / XInput clone",
            connection: ConnectionKind::Bluetooth,
            linearity: 0.70,
            ffb_strength: 0,
            operating_range_deg: None,
            axis_layout: AxisLayout::GamepadStickY,
            requires_separate_pedals: false,
            notes: "Se clone economico DirectInput non visto da GPL: prova x360ce nella cartella GPL (per-game DLL). Se XInput clone -> stesso trick Stick-Y.",
        },
    ]
}

/// Find preset by kind.
#[must_use]
pub fn preset_for(kind: ControllerKind) -> Option<ControllerPreset> {
    all_presets().into_iter().find(|p| p.kind == kind)
}

/// Validate that a preset's INI values are in range before writing.
pub fn validate_preset(preset: &ControllerPreset) -> Result<(), String> {
    if !(0.0..=1.0).contains(&preset.linearity) {
        return Err(format!(
            "linearity {} out of range 0.0-1.0",
            preset.linearity
        ));
    }
    if preset.ffb_strength > 100 {
        return Err(format!("ffb_strength {} > 100", preset.ffb_strength));
    }
    if let Some(deg) = preset.operating_range_deg
        && !(180..=1080).contains(&deg)
    {
        return Err(format!("operating_range {deg} not in 180-1080"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_presets_validate() {
        for p in all_presets() {
            validate_preset(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display_name));
        }
    }

    #[test]
    fn xbox_uses_stick_y_and_nonlinear() {
        let p = preset_for(ControllerKind::XboxSeriesX).unwrap();
        assert_eq!(p.axis_layout, AxisLayout::GamepadStickY);
        assert!((p.linearity - 0.70).abs() < f32::EPSILON);
        assert_eq!(p.ffb_strength, 0);
    }

    #[test]
    fn wheels_require_separate_pedals() {
        for kind in [
            ControllerKind::LogitechG29,
            ControllerKind::ThrustmasterT300,
            ControllerKind::FanatecCsl,
        ] {
            let p = preset_for(kind).unwrap();
            assert!(
                p.requires_separate_pedals,
                "{kind:?} should require separate pedals"
            );
            assert_eq!(p.axis_layout, AxisLayout::WheelSeparatePedals);
        }
    }

    #[test]
    fn ini_values_contain_expected_keys() {
        let p = preset_for(ControllerKind::LogitechG29).unwrap();
        let ini = p.ini_values();
        assert!(ini.contains_key("wheel"));
        assert!(ini.contains_key("pedals"));
        assert!(ini.contains_key("steeringLinearity"));
    }
}
