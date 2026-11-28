use leptos::prelude::*;

const PRESETS: [&str; 7] = [
    "fcs-core",
    "fcs-utils",
    "fcs-mapping",
    "fcs-cli",
    "fcs-qt",
    "wgpu/WGSL",
    "Qt Quick",
];

const FALLBACK_PRESET: &str = "default-preset";

#[allow(clippy::const_is_empty)]
fn resolved_presets() -> Vec<&'static str> {
    if PRESETS.is_empty() {
        vec![FALLBACK_PRESET]
    } else {
        PRESETS.to_vec()
    }
}

#[component]
pub fn TechSection() -> impl IntoView {
    let presets = resolved_presets();

    view! {
        <section class="tech-section">
            <div class="tech-inner">
                <div>
                    <div class="section-label">"// architecture"</div>
                    <h2>"Built for "<span>"performance"</span></h2>
                    <p style="color: var(--muted); margin-top: 1.5rem; line-height: 1.75; font-size: 0.95rem;">"Face Crop Studio is a Rust workspace with a clean crate separation: "<strong style="color: var(--text);">"fcs-core"</strong>" handles detection and crop maths, "<strong style="color: var(--text);">"fcs-utils"</strong>" provides enhancement and export, "<strong style="color: var(--text);">"fcs-mapping"</strong>" reads spreadsheets, and "<strong style="color: var(--text);">"fcs-qt"</strong>" / "<strong style="color: var(--text);">"fcs-cli"</strong>" are the surfaces."</p>
                    <p style="color: var(--muted); margin-top: 1rem; line-height: 1.75; font-size: 0.95rem;">"The detector runs on its own WGSL compute shaders or a built-in Rust CPU graph, with no ONNX Runtime needed. A batch shares one GPU context across enhancement and shape masking."</p>
                    <div class="presets-scroll" style="margin-top: 2rem;">
                        <For
                            each=move || presets.clone().into_iter()
                            key=|preset| *preset
                            children=move |preset| {
                                view! {
                                    <button type="button" class="preset-pill">
                                        {preset}
                                    </button>
                                }
                            }
                        />
                    </div>
                </div>
                <div>
                    <div class="code-block">
                        <div class="code-header">"fcs-cli — batch example"</div>
                        <pre style="white-space: pre-wrap; margin: 0;">
"# Batch crop to LinkedIn preset with GPU
fcs-cli \\
    --input ./photos/ \\
    --crop \\
    --preset linkedin \\
    --face-height-pct 60 \\
    --gpu \\
    --enhance true \\
    --min-quality medium \\
    --output-dir ./crops/

# Mapping-driven batch from Excel
fcs-cli \\
    --mapping-file roster.xlsx \\
    --mapping-source-col photo_path \\
    --mapping-output-col employee_id \\
    --crop \\
    --preset id-card \\
    --output-dir ./id_crops/

# Level the eyes in every crop
fcs-cli --input ./photos/ --crop --eye-line-align --output-dir ./crops/"
                        </pre>
                    </div>
                </div>
            </div>
        </section>
    }
}
