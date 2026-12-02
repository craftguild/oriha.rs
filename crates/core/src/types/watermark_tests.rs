use super::*;

#[test]
fn watermark_requires_explicit_caller_content() {
    let options = RenderOptions::default();
    assert!(options.watermark.is_none());
    let watermark = WatermarkOptions {
        text: "Draft".into(),
        image_src: Some("https://example.com/logo.svg".into()),
        opacity: Some(0.3),
    };
    let json = serde_json::to_value(&watermark).unwrap();
    assert_eq!(json["text"], "Draft");
    assert_eq!(json["imageSrc"], "https://example.com/logo.svg");
}
