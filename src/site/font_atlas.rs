#[cfg(any(target_arch = "wasm32", test))]
pub fn hack_18() -> ratzilla::backend::webgl2::FontAtlasData {
    ratzilla::backend::webgl2::FontAtlasData::from_binary(include_bytes!(
        "../../assets/font-atlases/hack-18.atlas"
    ))
    .expect("embedded Hack 18 font atlas should deserialize")
}

#[cfg(test)]
mod tests {
    use super::hack_18;

    #[test]
    fn hack_18_atlas_deserializes_with_runtime_beamterm_data() {
        let atlas = hack_18();

        assert_eq!(atlas.font_name.as_str(), "Hack");
        assert_eq!(atlas.cell_size, (13, 21));
        assert_eq!(atlas.glyphs.len(), 4636);
    }
}
