//! Formato de los números del Inspector: coma o punto decimal, sin valores no finitos y rotación
//! en grados (FR-004, FR-005, FR-007; research R-15).

use bevy::feathers::controls::{NumberFormat, NumberInputValue, UnitsFormat, UnitsRegistry};

/// Id del formato de posición y escala.
pub const DECIMAL_UNITS: &str = "dragon_decimal";
/// Id del formato de rotación (grados).
pub const DEGREES_UNITS: &str = "dragon_degrees";

/// Interpreta un número escrito por el usuario. Acepta `,` o `.` como separador decimal y un `°`
/// final; rechaza el texto vacío, lo que no es un número, `NaN` e infinito.
pub fn parse_number(text: &str) -> Option<f32> {
    let text = text.trim();
    let text = text.strip_suffix('°').unwrap_or(text).trim_end();
    if text.is_empty() {
        return None;
    }
    let value: f32 = text.replace(',', ".").parse().ok()?;
    value.is_finite().then_some(value)
}

/// Texto de un valor: dos decimales al mostrarlo y precisión completa al editarlo, para que
/// confirmar sin cambios devuelva exactamente el mismo número. Nunca muestra un cero negativo.
pub fn format_number(value: f32, editing: bool) -> String {
    let value = if value == 0.0 { 0.0 } else { value };
    if editing {
        return format!("{value}");
    }
    let text = format!("{value:.2}");
    if text == "-0.00" {
        "0.00".to_owned()
    } else {
        text
    }
}

fn as_f32(value: NumberInputValue) -> f32 {
    match value {
        NumberInputValue::F32(value) => value,
        NumberInputValue::F64(value) => value as f32,
        NumberInputValue::I32(value) => value as f32,
        NumberInputValue::I64(value) => value as f32,
    }
}

fn parse_value(text: &str) -> Result<NumberInputValue, String> {
    parse_number(text)
        .map(NumberInputValue::F32)
        .ok_or_else(|| format!("'{text}' no es un número válido"))
}

/// Posición y escala.
pub struct DecimalUnits;

impl UnitsFormat for DecimalUnits {
    fn id(&self) -> &'static str {
        DECIMAL_UNITS
    }

    fn format(&self, value: NumberInputValue, editing: bool) -> String {
        format_number(as_f32(value), editing)
    }

    fn parse(&self, value: String, _fmt: NumberFormat) -> Result<NumberInputValue, String> {
        parse_value(&value)
    }
}

/// Rotación: el valor ya está en grados; se muestra con `°` salvo al editar.
pub struct DegreesUnits;

impl UnitsFormat for DegreesUnits {
    fn id(&self) -> &'static str {
        DEGREES_UNITS
    }

    fn format(&self, value: NumberInputValue, editing: bool) -> String {
        let text = format_number(as_f32(value), editing);
        if editing {
            text
        } else {
            format!("{text}°")
        }
    }

    fn parse(&self, value: String, _fmt: NumberFormat) -> Result<NumberInputValue, String> {
        parse_value(&value)
    }
}

/// Registra los dos formatos en el registro de unidades de feathers.
pub fn register_units(registry: &mut UnitsRegistry) {
    registry.insert(&DecimalUnits).insert(&DegreesUnits);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_point_comma_sign_spaces_and_degrees() {
        assert_eq!(parse_number("1.5"), Some(1.5));
        assert_eq!(parse_number("1,5"), Some(1.5));
        assert_eq!(parse_number("-2"), Some(-2.0));
        assert_eq!(parse_number(" 3 "), Some(3.0));
        assert_eq!(parse_number("90°"), Some(90.0));
    }

    #[test]
    fn rejects_text_empty_and_non_finite() {
        for text in [
            "abc", "NaN", "nan", "inf", "-inf", "infinity", "", "  ", "°",
        ] {
            assert_eq!(parse_number(text), None, "{text:?}");
        }
    }

    #[test]
    fn display_has_two_decimals_and_no_negative_zero() {
        assert_eq!(format_number(1.0, false), "1.00");
        assert_eq!(format_number(-2.345, false), "-2.35");
        assert_eq!(format_number(-0.001, false), "0.00");
        assert_eq!(format_number(-0.0, true), "0");
    }

    #[test]
    fn editing_text_round_trips_exactly() {
        for value in [0.1f32, 1.0 / 3.0, -123.456_79, 1e-7, 89.999_99] {
            let text = format_number(value, true);
            assert_eq!(parse_number(&text), Some(value), "{text}");
        }
    }
}
