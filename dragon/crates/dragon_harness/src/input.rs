//! Entrada simulada (research R-29).
//!
//! Cada evento se escribe como lo hace `bevy_winit` (`forward_bevy_events`): como mensaje
//! específico **y** envuelto en `WindowEvent`. Al mover el puntero también se actualiza la posición
//! del cursor de la ventana. Así picking (que lee `WindowEvent`), la UI (que lee la posición de la
//! ventana) y la cámara y los atajos (que leen `ButtonInput`/`Accumulated*`) reciben lo mismo que
//! con una persona.

use bevy::input::keyboard::{Key, KeyboardInput};
use bevy::input::mouse::{MouseButtonInput, MouseMotion, MouseScrollUnit, MouseWheel};
use bevy::input::touch::TouchPhase;
use bevy::input::ButtonState;
use bevy::prelude::*;
use bevy::window::{CursorMoved, PrimaryWindow, WindowEvent};
use smol_str::SmolStr;

use crate::runner::StepCtx;

pub fn primary_window(world: &mut World) -> Option<Entity> {
    world
        .query_filtered::<Entity, With<PrimaryWindow>>()
        .iter(world)
        .next()
}

/// Mueve el puntero a `position` (píxeles lógicos de la ventana).
pub fn move_pointer(world: &mut World, ctx: &mut StepCtx, position: Vec2) {
    let Some(window) = primary_window(world) else {
        return;
    };
    let delta = position - ctx.pointer;
    ctx.pointer = position;
    if let Some(mut window) = world.get_mut::<Window>(window) {
        window.set_cursor_position(Some(position));
    }
    let moved = CursorMoved {
        window,
        position,
        delta: Some(delta),
    };
    world.write_message(moved.clone());
    world.write_message(WindowEvent::CursorMoved(moved));
    if delta != Vec2::ZERO {
        let motion = MouseMotion { delta };
        world.write_message(motion);
        world.write_message(WindowEvent::MouseMotion(motion));
    }
}

pub fn mouse_button(world: &mut World, button: MouseButton, pressed: bool) {
    let Some(window) = primary_window(world) else {
        return;
    };
    let input = MouseButtonInput {
        button,
        state: state(pressed),
        window,
    };
    world.write_message(input);
    world.write_message(WindowEvent::MouseButtonInput(input));
}

/// Gira la rueda `lines` líneas (positivo = hacia arriba / acercar).
pub fn wheel(world: &mut World, lines: f32) {
    let Some(window) = primary_window(world) else {
        return;
    };
    let wheel = MouseWheel {
        unit: MouseScrollUnit::Line,
        x: 0.0,
        y: lines,
        window,
        phase: TouchPhase::Moved,
    };
    world.write_message(wheel);
    world.write_message(WindowEvent::MouseWheel(wheel));
}

/// Una tecla del teclado simulado.
#[derive(Debug, Clone, PartialEq)]
pub struct SimKey {
    pub code: KeyCode,
    pub logical: Key,
    pub text: Option<SmolStr>,
}

impl SimKey {
    pub fn named(code: KeyCode, logical: Key) -> Self {
        Self {
            code,
            logical,
            text: None,
        }
    }

    pub fn enter() -> Self {
        Self {
            text: Some("\r".into()),
            ..Self::named(KeyCode::Enter, Key::Enter)
        }
    }

    pub fn escape() -> Self {
        Self::named(KeyCode::Escape, Key::Escape)
    }

    pub fn ctrl() -> Self {
        Self::named(KeyCode::ControlLeft, Key::Control)
    }

    pub fn shift() -> Self {
        Self::named(KeyCode::ShiftLeft, Key::Shift)
    }

    /// Tecla de un carácter imprimible. `None` si no hay una tecla conocida para él.
    pub fn character(c: char) -> Option<Self> {
        let code = char_key_code(c)?;
        let text: SmolStr = c.to_string().into();
        Some(Self {
            code,
            logical: Key::Character(text.clone()),
            text: Some(text),
        })
    }

    /// Letra como tecla de un atajo (`Ctrl+Z`): mismo `KeyCode`, carácter en minúscula.
    pub fn letter(c: char) -> Option<Self> {
        Self::character(c.to_ascii_lowercase())
    }
}

pub fn key(world: &mut World, key: &SimKey, pressed: bool) {
    let Some(window) = primary_window(world) else {
        return;
    };
    let input = KeyboardInput {
        key_code: key.code,
        logical_key: key.logical.clone(),
        state: state(pressed),
        // Como winit: el texto solo acompaña a la pulsación.
        text: if pressed { key.text.clone() } else { None },
        repeat: false,
        window,
    };
    world.write_message(input.clone());
    world.write_message(WindowEvent::KeyboardInput(input));
}

fn state(pressed: bool) -> ButtonState {
    if pressed {
        ButtonState::Pressed
    } else {
        ButtonState::Released
    }
}

/// Tecla física de un carácter, en un teclado de distribución estadounidense.
pub fn char_key_code(c: char) -> Option<KeyCode> {
    let code = match c.to_ascii_lowercase() {
        '0' => KeyCode::Digit0,
        '1' => KeyCode::Digit1,
        '2' => KeyCode::Digit2,
        '3' => KeyCode::Digit3,
        '4' => KeyCode::Digit4,
        '5' => KeyCode::Digit5,
        '6' => KeyCode::Digit6,
        '7' => KeyCode::Digit7,
        '8' => KeyCode::Digit8,
        '9' => KeyCode::Digit9,
        'a' => KeyCode::KeyA,
        'b' => KeyCode::KeyB,
        'c' => KeyCode::KeyC,
        'd' => KeyCode::KeyD,
        'e' => KeyCode::KeyE,
        'f' => KeyCode::KeyF,
        'g' => KeyCode::KeyG,
        'h' => KeyCode::KeyH,
        'i' => KeyCode::KeyI,
        'j' => KeyCode::KeyJ,
        'k' => KeyCode::KeyK,
        'l' => KeyCode::KeyL,
        'm' => KeyCode::KeyM,
        'n' => KeyCode::KeyN,
        'o' => KeyCode::KeyO,
        'p' => KeyCode::KeyP,
        'q' => KeyCode::KeyQ,
        'r' => KeyCode::KeyR,
        's' => KeyCode::KeyS,
        't' => KeyCode::KeyT,
        'u' => KeyCode::KeyU,
        'v' => KeyCode::KeyV,
        'w' => KeyCode::KeyW,
        'x' => KeyCode::KeyX,
        'y' => KeyCode::KeyY,
        'z' => KeyCode::KeyZ,
        ',' => KeyCode::Comma,
        '.' => KeyCode::Period,
        '-' => KeyCode::Minus,
        ' ' => KeyCode::Space,
        _ => return None,
    };
    Some(code)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn characters_used_by_the_scenarios_have_keys() {
        for c in "0123456789,.-holaHOLA ".chars() {
            assert!(SimKey::character(c).is_some(), "sin tecla para {c:?}");
        }
        assert_eq!(SimKey::character('°'), None);
    }

    #[test]
    fn character_key_carries_its_text() {
        let key = SimKey::character(',').unwrap();
        assert_eq!(key.code, KeyCode::Comma);
        assert_eq!(key.logical, Key::Character(",".into()));
        assert_eq!(key.text.as_deref(), Some(","));
    }
}
