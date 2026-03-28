use macroquad::{
    audio::{
        PlaySoundParams, Sound, load_sound_from_bytes, play_sound, set_sound_volume, stop_sound,
    },
    prelude::*,
    rand::gen_range,
};

const FULLSCREEN_VERTEX: &str = r#"#version 100
attribute vec3 position;
attribute vec2 texcoord;
attribute vec4 color0;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform mat4 Model;
uniform mat4 Projection;

void main() {
    gl_Position = Projection * Model * vec4(position, 1.0);
    uv = texcoord;
    color = color0 / 255.0;
}
"#;

const SCENE_FRAGMENT: &str = r#"#version 100
precision highp float;

varying vec2 uv;

uniform vec2 iResolution;
uniform float iTime;
uniform float camYaw;
uniform float camPitch;
uniform float camDist;
uniform float lensStrength;
uniform float diskIntensity;
uniform float pulse;

const float PI = 3.14159265359;

float hash21(vec2 p) {
    p = fract(p * vec2(123.34, 345.45));
    p += dot(p, p + 34.345);
    return fract(p.x * p.y);
}

float noise3(vec3 x) {
    vec3 p = floor(x);
    vec3 f = fract(x);
    f = f * f * (3.0 - 2.0 * f);

    float n = p.x + p.y * 57.0 + 113.0 * p.z;
    float a = hash21(vec2(n + 0.0, n + 1.0));
    float b = hash21(vec2(n + 57.0, n + 58.0));
    float c = hash21(vec2(n + 113.0, n + 114.0));
    float d = hash21(vec2(n + 170.0, n + 171.0));

    float e = mix(a, b, f.y);
    float g = mix(c, d, f.y);
    return mix(e, g, f.z);
}

float fbm(vec3 p) {
    float f = 0.0;
    float a = 0.5;
    for (int i = 0; i < 4; i++) {
        f += a * noise3(p);
        p *= 2.03;
        a *= 0.5;
    }
    return f;
}

mat3 rotX(float a) {
    float c = cos(a);
    float s = sin(a);
    return mat3(
        1.0, 0.0, 0.0,
        0.0, c, -s,
        0.0, s, c
    );
}

mat3 rotY(float a) {
    float c = cos(a);
    float s = sin(a);
    return mat3(
        c, 0.0, s,
        0.0, 1.0, 0.0,
        -s, 0.0, c
    );
}

vec3 skyColor(vec3 rd) {
    vec2 sph = vec2(atan(rd.z, rd.x) / (2.0 * PI) + 0.5, asin(clamp(rd.y, -1.0, 1.0)) / PI + 0.5);

    float nebula = fbm(vec3(sph * vec2(4.8, 3.2), iTime * 0.028));
    vec3 col = vec3(0.0022, 0.0028, 0.0067) + vec3(0.028, 0.018, 0.042) * nebula;

    vec3 galaxy_axis = normalize(vec3(0.33, 0.86, 0.39));
    float lat = abs(dot(rd, galaxy_axis));
    float galaxy_band = exp(-pow(lat * 6.8, 1.25));

    vec2 g_uv = vec2(atan(rd.y, rd.x), rd.z * 1.8 + iTime * 0.01);
    float galaxy_core = fbm(vec3(g_uv * vec2(1.2, 0.45), iTime * 0.016));
    float galaxy_dust = fbm(vec3(g_uv * vec2(2.3, 1.2) + vec2(5.1, -1.7), iTime * 0.021));
    vec3 galaxy_col = mix(vec3(0.16, 0.2, 0.32), vec3(0.95, 0.84, 0.66), galaxy_core);
    galaxy_col *= galaxy_band * (0.34 + 1.35 * galaxy_core) * (0.58 + 0.62 * galaxy_dust);
    col += galaxy_col * 1.08;

    float cluster = fbm(vec3(g_uv * vec2(5.0, 2.4) + vec2(17.0, -9.0), iTime * 0.012));
    col += vec3(0.22, 0.2, 0.15) * galaxy_band * pow(cluster, 4.8) * 1.5;

    vec2 cell_small = floor(sph * vec2(3300.0, 1900.0));
    float h_small = hash21(cell_small);
    float star_small = smoothstep(0.99795, 1.0, h_small);
    float tw_small = 0.76 + 0.24 * sin(iTime * (1.3 + 0.8 * hash21(cell_small + 11.3)) + h_small * 30.0);
    vec3 col_small = mix(vec3(1.0, 0.95, 0.88), vec3(0.65, 0.8, 1.0), hash21(cell_small + 3.9));
    col += col_small * star_small * tw_small * 2.2;

    vec2 cell_mid = floor(sph * vec2(1200.0, 700.0));
    float h_mid = hash21(cell_mid + 41.0);
    float star_mid = smoothstep(0.9957, 1.0, h_mid);
    vec3 col_mid = mix(vec3(1.0, 0.9, 0.8), vec3(0.74, 0.86, 1.0), hash21(cell_mid + 8.2));
    col += col_mid * star_mid * (1.4 + 3.4 * hash21(cell_mid + 2.2));

    vec2 cell_big = floor(sph * vec2(360.0, 220.0));
    float h_big = hash21(cell_big + 89.0);
    float star_big = smoothstep(0.9892, 1.0, h_big);
    vec3 col_big = mix(vec3(1.0, 0.92, 0.78), vec3(0.62, 0.76, 1.0), hash21(cell_big + 5.7));
    col += col_big * star_big * (2.5 + 6.2 * hash21(cell_big + 12.7));

    float procedural_stars = pow(
        max(
            0.0,
            sin(rd.x * 760.0 + iTime * 0.03)
                * sin(rd.y * 690.0 - iTime * 0.02)
                * sin(rd.z * 720.0 + iTime * 0.017)
        ),
        26.0
    );
    col += vec3(1.0, 0.96, 0.88) * procedural_stars * 1.8;

    float milky_haze = pow(galaxy_band, 1.3) * (0.35 + 0.65 * fbm(rd * 18.0 + vec3(2.7, -1.1, 0.4)));
    col += vec3(0.2, 0.24, 0.31) * milky_haze * 0.95;

    return col * 3.8;
}

vec3 accel(vec3 pos, float h2) {
    float r2 = dot(pos, pos);
    float r5 = r2 * r2 * sqrt(max(r2, 1e-7));
    return -1.5 * h2 * pos / max(r5, 1e-6) * lensStrength;
}

vec3 diskColor(float r, float phi, float beaming) {
    float inner = 1.0 - clamp((r - 1.35) / (12.2 - 1.35), 0.0, 1.0);
    float spiral = 0.5 + 0.5 * sin(phi * 8.0 - iTime * 1.8 + inner * 9.0);
    float filament = 0.4 + 0.6 * fbm(vec3(phi * 1.7, r * 0.8, iTime * 0.2));
    float density = pow(inner, 0.42) * mix(0.2, 1.0, spiral) * filament;

    vec3 red = vec3(0.30, 0.03, 0.02);
    vec3 warm = vec3(1.0, 0.47, 0.12);
    vec3 hot = vec3(1.0, 0.98, 0.9);

    vec3 c = mix(red, warm, smoothstep(0.05, 0.9, inner));
    c = mix(c, hot, pow(inner, 2.8) * (0.3 + 0.7 * beaming));

    return c * density * (0.24 + 1.9 * diskIntensity);
}

vec3 trace(vec3 ro, vec3 rd) {
    vec3 pos = ro;
    vec3 vel = normalize(rd);

    vec3 hv = cross(ro, vel);
    float h2 = dot(hv, hv);

    vec3 col = vec3(0.0);
    float trans = 1.0;
    float prev_y = pos.y;

    for (int i = 0; i < 260; i++) {
        float r = length(pos);

        if (r < 1.03) {
            return vec3(0.0);
        }
        if (r > 120.0) {
            col += trans * skyColor(vel);
            break;
        }

        float dt = clamp(0.026 * r, 0.018, 0.18);
        float next_y = pos.y + vel.y * dt;

        if (prev_y * next_y < 0.0) {
            float t = abs(prev_y) / max(abs(prev_y) + abs(next_y), 1e-4);
            vec3 hit = pos + vel * dt * t;
            float rr = length(hit.xz);

            if (rr > 1.35 && rr < 12.2) {
                float phi = atan(hit.z, hit.x);
                vec3 tangent = normalize(vec3(-hit.z, 0.0, hit.x));
                float beaming = pow(clamp(dot(tangent, -vel) * 0.5 + 0.5, 0.0, 1.0), 3.6);

                vec3 dcol = diskColor(rr, phi, beaming);
                float alpha = clamp(0.09 + (1.0 - rr / 12.2) * 0.25, 0.0, 0.52);

                col += trans * dcol * alpha;
                trans *= (1.0 - alpha);
            }
        }

        vel = normalize(vel + accel(pos, h2) * dt);
        pos += vel * dt;
        prev_y = pos.y;

        if (trans < 0.01) {
            col += trans * skyColor(vel);
            break;
        }
    }

    float impact = length(cross(ro, rd));
    float photon_ring = exp(-pow((impact - 2.6) / 0.17, 2.0));
    col += vec3(1.0, 0.9, 0.7) * photon_ring * 0.88;

    float pulse_ring = exp(-pow((impact - 2.8) / 0.25, 2.0));
    col += vec3(0.72, 0.86, 1.0) * pulse_ring * pulse * 0.35;

    float grav_halo = exp(-pow((impact - 3.35) / 1.05, 2.0));
    col += vec3(0.18, 0.1, 0.06) * grav_halo * 0.42;

    float jet = exp(-pow(abs(rd.y) * 12.0, 1.35)) * exp(-pow((impact - 3.0) / 1.7, 2.0));
    col += vec3(0.28, 0.48, 0.7) * jet * 0.08;

    return col;
}

void main() {
    vec2 frag = gl_FragCoord.xy;
    vec2 p = (frag * 2.0 - iResolution.xy) / iResolution.y;

    vec3 ro = vec3(0.0, 0.0, camDist);
    mat3 cam = rotY(camYaw) * rotX(camPitch);
    ro = cam * ro;
    vec3 rd = normalize(cam * vec3(p, -1.8));

    vec3 col = trace(ro, rd);
    gl_FragColor = vec4(col, 1.0);
}
"#;

const BRIGHT_FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;
uniform float threshold;

void main() {
    vec3 c = texture2D(Texture, uv).rgb * color.rgb;
    float luma = dot(c, vec3(0.2126, 0.7152, 0.0722));
    float t = smoothstep(threshold, threshold + 0.25, luma);
    gl_FragColor = vec4(c * t, 1.0);
}
"#;

const BLUR_FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;
uniform vec2 texelSize;
uniform vec2 direction;

void main() {
    vec3 sum = vec3(0.0);

    sum += texture2D(Texture, uv).rgb * 0.227027;
    sum += texture2D(Texture, uv + direction * texelSize * 1.384615).rgb * 0.316216;
    sum += texture2D(Texture, uv - direction * texelSize * 1.384615).rgb * 0.316216;
    sum += texture2D(Texture, uv + direction * texelSize * 3.230769).rgb * 0.070270;
    sum += texture2D(Texture, uv - direction * texelSize * 3.230769).rgb * 0.070270;

    gl_FragColor = vec4(sum * color.rgb, 1.0);
}
"#;

const COMPOSITE_FRAGMENT: &str = r#"#version 100
precision mediump float;

varying lowp vec2 uv;
varying lowp vec4 color;

uniform sampler2D Texture;
uniform sampler2D BloomTex;
uniform float bloomStrength;
uniform float exposure;
uniform float gamma;

void main() {
    vec3 base = texture2D(Texture, uv).rgb * color.rgb;
    vec3 bloom = texture2D(BloomTex, uv).rgb;

    vec3 col = base + bloom * bloomStrength;

    col = vec3(1.0) - exp(-col * exposure);
    col = pow(max(col, vec3(0.0)), vec3(1.0 / gamma));

    gl_FragColor = vec4(col, 1.0);
}
"#;

const EVENT_HORIZON: f32 = 1.03;
const MAX_PARTICLES: usize = 520;
const MAX_TRAIL: usize = 16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MatterKind {
    Planet,
    Meteor,
    Rock,
    Gas,
}

impl MatterKind {
    fn random(infall: bool) -> Self {
        let r = gen_range(0.0, 1.0);
        if infall {
            if r < 0.10 {
                Self::Planet
            } else if r < 0.45 {
                Self::Meteor
            } else if r < 0.73 {
                Self::Rock
            } else {
                Self::Gas
            }
        } else if r < 0.18 {
            Self::Planet
        } else if r < 0.38 {
            Self::Meteor
        } else if r < 0.74 {
            Self::Rock
        } else {
            Self::Gas
        }
    }

    fn hawking_quanta(self) -> usize {
        match self {
            Self::Planet => 11,
            Self::Meteor => 8,
            Self::Rock => 6,
            Self::Gas => 5,
        }
    }
}

#[derive(Clone)]
struct MatterParticle {
    kind: MatterKind,
    pos: Vec3,
    vel: Vec3,
    trail: Vec<Vec3>,
    radius: f32,
    heat: f32,
    age: f32,
    gravity_bias: f32,
    drag: f32,
    trail_budget: usize,
    sparkle: f32,
}

#[derive(Clone)]
struct HawkingSpark {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    ttl: f32,
    radius: f32,
}

#[derive(Clone)]
struct BackgroundStar {
    uv: Vec2,
    size: f32,
    color: Color,
    twinkle: f32,
}

#[derive(Clone)]
struct AudioBank {
    rumble: Sound,
    wind: Sound,
    hawking: Sound,
}

fn noise(seed: &mut u32) -> f32 {
    *seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
    (((*seed >> 8) & 0x00FF_FFFF) as f32 / 16_777_215.0) * 2.0 - 1.0
}

fn wav_from_samples(samples: &[i16], sample_rate: u32) -> Vec<u8> {
    let mut bytes = Vec::with_capacity(44 + samples.len() * 2);
    let data_size = (samples.len() * 2) as u32;
    let chunk_size = 36 + data_size;
    let byte_rate = sample_rate * 2;
    let block_align = 2u16;

    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&chunk_size.to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes());
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&byte_rate.to_le_bytes());
    bytes.extend_from_slice(&block_align.to_le_bytes());
    bytes.extend_from_slice(&16u16.to_le_bytes());
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_size.to_le_bytes());

    for s in samples {
        bytes.extend_from_slice(&s.to_le_bytes());
    }

    bytes
}

fn generate_background_stars(count: usize) -> Vec<BackgroundStar> {
    let mut stars = Vec::with_capacity(count);
    for _ in 0..count {
        let warm = gen_range(0.0, 1.0);
        let color = if warm < 0.62 {
            Color::new(1.0, 0.96, 0.9, 1.0)
        } else {
            Color::new(0.75, 0.84, 1.0, 1.0)
        };
        stars.push(BackgroundStar {
            uv: vec2(gen_range(0.0, 1.0), gen_range(0.0, 1.0)),
            size: gen_range(0.45, 2.2),
            color,
            twinkle: gen_range(0.0, 1.0),
        });
    }
    stars
}

fn synth_blackhole_rumble_wav() -> Vec<u8> {
    let sample_rate = 44_100u32;
    let seconds = 6.0f32;
    let count = (sample_rate as f32 * seconds) as usize;
    let mut samples = Vec::with_capacity(count);
    let mut seed = 0x1234ABCDu32;
    let mut smooth = 0.0f32;

    for i in 0..count {
        let t = i as f32 / sample_rate as f32;
        let drone = 0.32 * (std::f32::consts::TAU * 42.0 * t).sin()
            + 0.25 * (std::f32::consts::TAU * 59.0 * t + 0.3 * (t * 0.8).sin()).sin()
            + 0.16 * (std::f32::consts::TAU * 86.0 * t).sin()
            + 0.11 * (std::f32::consts::TAU * 128.0 * t).sin()
            + 0.08 * (std::f32::consts::TAU * 176.0 * t).sin();
        let n = noise(&mut seed);
        smooth = smooth * 0.97 + n * 0.03;
        let pulse = 0.55 + 0.45 * (t * 0.37).sin().abs();
        let v = (drone * 0.58 + smooth * 0.2) * pulse;
        samples.push((v.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
    }

    wav_from_samples(&samples, sample_rate)
}

fn synth_horizon_wind_wav() -> Vec<u8> {
    let sample_rate = 44_100u32;
    let seconds = 5.0f32;
    let count = (sample_rate as f32 * seconds) as usize;
    let mut samples = Vec::with_capacity(count);
    let mut seed = 0xBEEFF00Du32;
    let mut lp = 0.0f32;

    for i in 0..count {
        let t = i as f32 / sample_rate as f32;
        let n = noise(&mut seed);
        lp = lp * 0.92 + n * 0.08;
        let high = n - lp;
        let shimmer = (std::f32::consts::TAU * (850.0 + 180.0 * (t * 0.3).sin()) * t).sin()
            + 0.45 * (std::f32::consts::TAU * (1200.0 + 260.0 * (t * 0.7).sin()) * t).sin();
        let envelope = 0.35 + 0.65 * ((t * 0.2).sin() * 0.5 + 0.5);
        let v = high * 0.58 * envelope + shimmer * 0.12;
        samples.push((v.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
    }

    wav_from_samples(&samples, sample_rate)
}

fn synth_hawking_chirp_wav() -> Vec<u8> {
    let sample_rate = 44_100u32;
    let seconds = 0.72f32;
    let count = (sample_rate as f32 * seconds) as usize;
    let mut samples = Vec::with_capacity(count);
    let mut seed = 0xDEADBEEFu32;
    let dt = 1.0 / sample_rate as f32;
    let mut lp = 0.0f32;

    for i in 0..count {
        let t = i as f32 * dt;
        let x = t / seconds;

        let n = noise(&mut seed);
        lp = lp * 0.965 + n * 0.035;
        let hp = n - lp;

        let attack = (1.0 - (-x * 95.0).exp()).clamp(0.0, 1.0);
        let decay = (-x * 5.6).exp();
        let env = attack * decay;

        let sub_freq = 44.0 + 18.0 * (1.0 - x);
        let body_freq = 92.0 + 58.0 * (1.0 - x);
        let crack_freq = 260.0 + 180.0 * (1.0 - x).powf(0.55);

        let sub = (std::f32::consts::TAU * sub_freq * t).sin();
        let body = (std::f32::consts::TAU * body_freq * t + 0.35 * (t * 7.0).sin()).sin();
        let crack = (std::f32::consts::TAU * crack_freq * t).sin();

        let impact = env * (sub * 0.78 + body * 0.56 + crack * 0.22);
        let hiss_env = (-x * 2.6).exp() * (1.0 - (-x * 24.0).exp());
        let hiss = hp * 0.52 * hiss_env;

        let tail = 0.22
            * (-x * 3.8).exp()
            * (std::f32::consts::TAU * (130.0 + 70.0 * (1.0 - x)) * t).sin();

        let v = impact + hiss + tail;
        samples.push((v.clamp(-1.0, 1.0) * i16::MAX as f32) as i16);
    }

    wav_from_samples(&samples, sample_rate)
}

async fn load_audio_bank() -> Option<AudioBank> {
    let rumble_wav = synth_blackhole_rumble_wav();
    let wind_wav = synth_horizon_wind_wav();
    let hawking_wav = synth_hawking_chirp_wav();

    let rumble = load_sound_from_bytes(&rumble_wav).await.ok()?;
    let wind = load_sound_from_bytes(&wind_wav).await.ok()?;
    let hawking = load_sound_from_bytes(&hawking_wav).await.ok()?;

    Some(AudioBank {
        rumble,
        wind,
        hawking,
    })
}

fn make_target(w: u32, h: u32) -> RenderTarget {
    let rt = render_target(w, h);
    rt.texture.set_filter(FilterMode::Linear);
    rt
}

#[derive(Clone)]
struct RenderTargets {
    w: u32,
    h: u32,
    bw: u32,
    bh: u32,
    scene: RenderTarget,
    bright: RenderTarget,
    blur_a: RenderTarget,
    blur_b: RenderTarget,
}

impl RenderTargets {
    fn new(w: u32, h: u32) -> Self {
        let bw = (w / 2).max(1);
        let bh = (h / 2).max(1);

        Self {
            w,
            h,
            bw,
            bh,
            scene: make_target(w, h),
            bright: make_target(bw, bh),
            blur_a: make_target(bw, bh),
            blur_b: make_target(bw, bh),
        }
    }
}

struct App {
    scene_mat: Material,
    bright_mat: Material,
    blur_mat: Material,
    composite_mat: Material,
    targets: RenderTargets,
    cam_yaw: f32,
    cam_pitch: f32,
    cam_dist: f32,
    lens_strength: f32,
    disk_intensity: f32,
    bloom_strength: f32,
    exposure: f32,
    gamma: f32,
    threshold: f32,
    blur_passes: usize,
    pulse: f32,
    paused: bool,
    auto_rotate: bool,
    sim_time: f32,
    time_scale: f32,
    particles: Vec<MatterParticle>,
    hawking: Vec<HawkingSpark>,
    stars: Vec<BackgroundStar>,
    total_spawned: u64,
    swallowed: u64,
    escaped: u64,
    audio: Option<AudioBank>,
    audio_started: bool,
    muted: bool,
    hawking_sound_cooldown: f32,
}

impl App {
    fn new(
        scene_mat: Material,
        bright_mat: Material,
        blur_mat: Material,
        composite_mat: Material,
        audio: Option<AudioBank>,
    ) -> Self {
        let w = screen_width().max(1.0) as u32;
        let h = screen_height().max(1.0) as u32;

        let mut app = Self {
            scene_mat,
            bright_mat,
            blur_mat,
            composite_mat,
            targets: RenderTargets::new(w, h),
            cam_yaw: 1.24,
            cam_pitch: 0.22,
            cam_dist: 22.5,
            lens_strength: 1.32,
            disk_intensity: 1.5,
            bloom_strength: 0.94,
            exposure: 1.34,
            gamma: 2.1,
            threshold: 0.53,
            blur_passes: 5,
            pulse: 0.0,
            paused: false,
            auto_rotate: false,
            sim_time: 0.0,
            time_scale: 1.0,
            particles: Vec::new(),
            hawking: Vec::new(),
            stars: generate_background_stars(720),
            total_spawned: 0,
            swallowed: 0,
            escaped: 0,
            audio,
            audio_started: false,
            muted: false,
            hawking_sound_cooldown: 0.0,
        };

        for _ in 0..36 {
            app.spawn_particle(false);
            app.spawn_particle(true);
        }

        app
    }

    fn ensure_targets(&mut self) {
        let w = screen_width().max(1.0) as u32;
        let h = screen_height().max(1.0) as u32;
        if w != self.targets.w || h != self.targets.h {
            self.targets = RenderTargets::new(w, h);
        }
    }

    fn begin_target(rt: &RenderTarget, w: f32, h: f32) {
        set_camera(&Camera2D {
            render_target: Some(rt.clone()),
            zoom: vec2(2.0 / w, -2.0 / h),
            target: vec2(w * 0.5, h * 0.5),
            ..Default::default()
        });
        clear_background(BLACK);
    }

    fn draw_fullscreen_texture(tex: &Texture2D, w: f32, h: f32) {
        draw_texture_ex(
            tex,
            0.0,
            0.0,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
    }

    fn start_ambient_audio(&mut self) {
        if self.audio_started || self.muted {
            return;
        }
        let Some(audio) = &self.audio else {
            return;
        };

        play_sound(
            &audio.rumble,
            PlaySoundParams {
                looped: true,
                volume: 0.56,
            },
        );
        play_sound(
            &audio.wind,
            PlaySoundParams {
                looped: true,
                volume: 0.42,
            },
        );
        self.audio_started = true;
    }

    fn stop_ambient_audio(&mut self) {
        let Some(audio) = &self.audio else {
            return;
        };
        stop_sound(&audio.rumble);
        stop_sound(&audio.wind);
        self.audio_started = false;
    }

    fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            self.stop_ambient_audio();
        } else {
            self.start_ambient_audio();
        }
    }

    fn trigger_hawking_audio(&mut self, quanta: usize) {
        if self.muted || self.hawking_sound_cooldown > 0.0 {
            return;
        }
        let Some(audio) = &self.audio else {
            return;
        };

        let volume = (0.45 + quanta as f32 * 0.035).clamp(0.30, 1.0);
        play_sound(
            &audio.hawking,
            PlaySoundParams {
                looped: false,
                volume,
            },
        );
        self.hawking_sound_cooldown = 0.04;
    }

    fn play_test_chirp(&mut self) {
        if self.muted {
            return;
        }
        self.start_ambient_audio();
        let Some(audio) = &self.audio else {
            return;
        };
        play_sound(
            &audio.hawking,
            PlaySoundParams {
                looped: false,
                volume: 1.0,
            },
        );
    }

    fn add_particle_infall(&mut self) {
        for _ in 0..6 {
            self.spawn_particle(true);
        }
        self.pulse = (self.pulse + 0.35).min(2.0);
    }

    fn add_particle_orbit(&mut self) {
        for _ in 0..6 {
            self.spawn_particle(false);
        }
    }

    fn add_burst(&mut self) {
        for i in 0..42 {
            self.spawn_particle(i % 3 != 0);
        }
        self.pulse = (self.pulse + 0.65).min(2.5);
    }

    fn spawn_particle(&mut self, infall: bool) {
        if self.particles.len() >= MAX_PARTICLES {
            self.particles.swap_remove(0);
        }

        let kind = MatterKind::random(infall);
        let angle = gen_range(0.0, std::f32::consts::TAU);
        let radius = if infall {
            gen_range(8.5, 18.0)
        } else {
            gen_range(6.0, 14.0)
        };

        let y = gen_range(-0.35, 0.35);
        let mut pos = vec3(radius * angle.cos(), y, radius * angle.sin());

        let tangent = vec3(-angle.sin(), 0.0, angle.cos()).normalize();
        let inward = -pos.normalize();
        let r = pos.length();

        let (
            tangential_infall,
            tangential_orbit,
            radial_infall,
            radial_orbit,
            jitter_amp,
            radius_scale,
            heat_seed,
            gravity_bias,
            drag,
            trail_budget,
        ) = match kind {
            MatterKind::Planet => (
                (0.85, 1.0),
                (0.95, 1.05),
                (0.04, 0.14),
                (-0.015, 0.02),
                0.014,
                1.95,
                0.28,
                1.0,
                0.9992,
                8,
            ),
            MatterKind::Meteor => (
                (0.32, 0.62),
                (0.68, 0.9),
                (0.22, 0.56),
                (0.02, 0.1),
                0.055,
                0.72,
                0.65,
                1.18,
                0.994,
                MAX_TRAIL,
            ),
            MatterKind::Rock => (
                (0.46, 0.78),
                (0.78, 0.98),
                (0.12, 0.35),
                (-0.02, 0.05),
                0.03,
                1.02,
                0.48,
                1.05,
                0.9972,
                12,
            ),
            MatterKind::Gas => (
                (0.24, 0.52),
                (0.55, 0.8),
                (0.08, 0.3),
                (-0.01, 0.03),
                0.08,
                1.55,
                0.36,
                0.86,
                0.989,
                MAX_TRAIL,
            ),
        };

        let circular_speed = (4.6 / (r - 0.8).max(1.0)).sqrt();
        let tangential = if infall {
            circular_speed * gen_range(tangential_infall.0, tangential_infall.1)
        } else {
            circular_speed * gen_range(tangential_orbit.0, tangential_orbit.1)
        };
        let radial = if infall {
            gen_range(radial_infall.0, radial_infall.1)
        } else {
            gen_range(radial_orbit.0, radial_orbit.1)
        };

        let jitter = vec3(
            gen_range(-jitter_amp, jitter_amp),
            gen_range(-jitter_amp, jitter_amp),
            gen_range(-jitter_amp, jitter_amp),
        );

        let vel = tangent * tangential + inward * radial + jitter;
        pos.y += gen_range(-0.15, 0.15);

        self.particles.push(MatterParticle {
            kind,
            pos,
            vel,
            trail: vec![pos],
            radius: gen_range(1.5, 3.4) * radius_scale,
            heat: gen_range(heat_seed * 0.7, heat_seed * 1.25),
            age: 0.0,
            gravity_bias,
            drag,
            trail_budget,
            sparkle: gen_range(0.0, 1.0),
        });
        self.total_spawned += 1;
    }

    fn spawn_hawking(&mut self, origin: Vec3, amount: usize) {
        for _ in 0..amount {
            let outward = origin.normalize_or_zero();
            let noise = vec3(
                gen_range(-1.0, 1.0),
                gen_range(-1.0, 1.0),
                gen_range(-1.0, 1.0),
            )
            .normalize_or_zero();
            let dir = (outward * 0.74 + noise * 0.9).normalize_or_zero();
            let speed = gen_range(2.5, 6.8);

            self.hawking.push(HawkingSpark {
                pos: origin + outward * gen_range(0.07, 0.25),
                vel: dir * speed,
                life: 1.0,
                ttl: gen_range(0.35, 0.95),
                radius: gen_range(0.9, 2.1),
            });
        }

        if self.hawking.len() > 220 {
            let overflow = self.hawking.len() - 220;
            self.hawking.drain(0..overflow);
        }
    }

    fn schwarzschild_like_accel(pos: Vec3, lens_strength: f32) -> Vec3 {
        let r = pos.length().max(EVENT_HORIZON + 0.01);
        let safe = (r - EVENT_HORIZON).max(0.05);
        let mag = 4.2 * lens_strength / (safe * safe * r);
        -pos * mag
    }

    fn step_particles(&mut self, dt: f32) {
        let mut survivors = Vec::with_capacity(self.particles.len());
        let mut hawking_events = Vec::new();
        let lens_strength = self.lens_strength;

        for mut p in self.particles.drain(..) {
            let sub_dt = dt * 0.5;
            for _ in 0..2 {
                let r = p.pos.length().max(EVENT_HORIZON + 0.04);
                let a = Self::schwarzschild_like_accel(p.pos, lens_strength) * p.gravity_bias;
                p.vel += a * sub_dt;

                let swirl_axis = vec3(-p.pos.z, 0.0, p.pos.x).normalize_or_zero();
                let swirl_gain = match p.kind {
                    MatterKind::Gas => 0.42,
                    MatterKind::Meteor => 0.17,
                    MatterKind::Rock => 0.11,
                    MatterKind::Planet => 0.06,
                };
                p.vel += swirl_axis * (swirl_gain * sub_dt / (r + 0.8));

                p.vel *= p.drag.powf(sub_dt * 60.0);
                let speed = p.vel.length();
                let speed_cap = match p.kind {
                    MatterKind::Planet => 11.5,
                    MatterKind::Meteor => 19.0,
                    MatterKind::Rock => 15.5,
                    MatterKind::Gas => 13.0,
                };
                if speed > speed_cap {
                    p.vel *= speed_cap / speed;
                }
                p.pos += p.vel * sub_dt;
            }

            p.age += dt;
            let r = p.pos.length();
            let speed = p.vel.length();
            let horizon_heat = 1.0 / (r - 0.82).max(0.18);
            let heating = match p.kind {
                MatterKind::Planet => 0.05 * speed + 0.24 * horizon_heat,
                MatterKind::Meteor => 0.22 * speed + 0.52 * horizon_heat,
                MatterKind::Rock => 0.12 * speed + 0.34 * horizon_heat,
                MatterKind::Gas => 0.08 * speed + 0.66 * horizon_heat,
            };
            p.heat = (p.heat * 0.87 + heating * 0.13).min(2.8);

            if p.trail.len() >= p.trail_budget {
                p.trail.remove(0);
            }
            p.trail.push(p.pos);

            if r < EVENT_HORIZON + 0.02 {
                self.swallowed += 1;
                let origin = p.pos.normalize_or_zero() * (EVENT_HORIZON + 0.09);
                hawking_events.push((origin, p.kind.hawking_quanta()));
                continue;
            }

            if r > 72.0 || p.age > 90.0 {
                self.escaped += 1;
                continue;
            }

            survivors.push(p);
        }

        self.particles = survivors;

        let mut emitted_quanta = 0usize;
        for (origin, amount) in hawking_events {
            emitted_quanta += amount;
            self.spawn_hawking(origin, amount);
        }
        if emitted_quanta > 0 {
            self.trigger_hawking_audio(emitted_quanta);
        }

        let mut sparks = Vec::with_capacity(self.hawking.len());
        for mut s in self.hawking.drain(..) {
            s.pos += s.vel * dt;
            s.vel *= 0.985;
            s.life -= dt / s.ttl;
            if s.life > 0.0 && s.pos.length() < 70.0 {
                sparks.push(s);
            }
        }
        self.hawking = sparks;
    }

    fn color_lerp(a: Color, b: Color, t: f32) -> Color {
        let tt = t.clamp(0.0, 1.0);
        Color::new(
            a.r + (b.r - a.r) * tt,
            a.g + (b.g - a.g) * tt,
            a.b + (b.b - a.b) * tt,
            a.a + (b.a - a.a) * tt,
        )
    }

    fn button(rect: Rect, text: &str, accent: bool) -> bool {
        let (mx, my) = mouse_position();
        let hovered = rect.contains(vec2(mx, my));
        let clicked = hovered && is_mouse_button_pressed(MouseButton::Left);

        let base = if accent {
            Color::new(0.88, 0.33, 0.13, 0.92)
        } else {
            Color::new(0.07, 0.11, 0.2, 0.9)
        };
        let hover = if accent {
            Color::new(0.97, 0.42, 0.2, 1.0)
        } else {
            Color::new(0.12, 0.17, 0.3, 0.98)
        };

        draw_rectangle(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            if hovered { hover } else { base },
        );
        draw_rectangle_lines(
            rect.x,
            rect.y,
            rect.w,
            rect.h,
            1.0,
            Color::new(0.92, 0.96, 1.0, 0.26),
        );

        let dim = measure_text(text, None, 22, 1.0);
        draw_text(
            text,
            rect.x + (rect.w - dim.width) * 0.5,
            rect.y + rect.h * 0.65,
            22.0,
            Color::new(0.97, 0.98, 1.0, 1.0),
        );

        clicked
    }

    fn rot_x(v: Vec3, a: f32) -> Vec3 {
        let (s, c) = a.sin_cos();
        vec3(v.x, c * v.y - s * v.z, s * v.y + c * v.z)
    }

    fn rot_y(v: Vec3, a: f32) -> Vec3 {
        let (s, c) = a.sin_cos();
        vec3(c * v.x + s * v.z, v.y, -s * v.x + c * v.z)
    }

    fn camera_rotate(v: Vec3, yaw: f32, pitch: f32) -> Vec3 {
        Self::rot_y(Self::rot_x(v, pitch), yaw)
    }

    fn camera_unrotate(v: Vec3, yaw: f32, pitch: f32) -> Vec3 {
        Self::rot_x(Self::rot_y(v, -yaw), -pitch)
    }

    fn camera_position(&self) -> Vec3 {
        Self::camera_rotate(vec3(0.0, 0.0, self.cam_dist), self.cam_yaw, self.cam_pitch)
    }

    fn world_to_screen(&self, world_pos: Vec3) -> Option<(Vec2, f32)> {
        let ro = self.camera_position();
        let local = Self::camera_unrotate(world_pos - ro, self.cam_yaw, self.cam_pitch);

        if local.z >= -0.08 {
            return None;
        }

        let h = self.targets.h as f32;
        let w = self.targets.w as f32;

        let p = vec2(-1.8 * local.x / local.z, -1.8 * local.y / local.z);
        let sx = (p.x * h + w) * 0.5;
        let sy_gl = (p.y * h + h) * 0.5;
        let sy = h - sy_gl;

        if sx < -80.0 || sx > w + 80.0 || sy < -80.0 || sy > h + 80.0 {
            return None;
        }

        Some((vec2(sx, sy), -local.z))
    }

    fn draw_particle_glow(pos: Vec2, r: f32, col: Color) {
        draw_circle(pos.x, pos.y, r * 2.5, Color::new(col.r, col.g, col.b, 0.06));
        draw_circle(pos.x, pos.y, r * 1.7, Color::new(col.r, col.g, col.b, 0.18));
        draw_circle(pos.x, pos.y, r, col);
    }

    fn particle_mix_counts(&self) -> (usize, usize, usize, usize) {
        let mut planets = 0;
        let mut meteors = 0;
        let mut rocks = 0;
        let mut gas = 0;

        for p in &self.particles {
            match p.kind {
                MatterKind::Planet => planets += 1,
                MatterKind::Meteor => meteors += 1,
                MatterKind::Rock => rocks += 1,
                MatterKind::Gas => gas += 1,
            }
        }

        (planets, meteors, rocks, gas)
    }

    fn draw_space_backdrop(&self) {
        let w = self.targets.w as f32;
        let h = self.targets.h as f32;

        let center = self.world_to_screen(Vec3::ZERO).map(|x| x.0).unwrap_or(vec2(w * 0.5, h * 0.5));
        let horizon_px = match (
            self.world_to_screen(Vec3::ZERO),
            self.world_to_screen(vec3(EVENT_HORIZON, 0.0, 0.0)),
        ) {
            (Some((c, _)), Some((rim, _))) => (rim - c).length().max(10.0),
            _ => 110.0,
        };

        // Milky-way-like soft galaxy band.
        for i in 0..56 {
            let t = i as f32 / 55.0;
            let x = -0.22 * w + 1.44 * w * t;
            let y = h * 0.24 + (t - 0.5) * h * 0.36 + (t * 9.0 + self.sim_time * 0.02).sin() * h * 0.02;
            let rad = h * (0.08 + 0.11 * (1.0 - (t - 0.5).abs() * 1.5).max(0.0));
            let dust = 0.5 + 0.5 * ((t * 21.0 + self.sim_time * 0.03).sin());
            let c = Color::new(0.32, 0.35, 0.42, 0.012 + 0.015 * dust);
            draw_circle(x, y, rad, c);
        }

        for star in &self.stars {
            let x = star.uv.x * w;
            let y = star.uv.y * h;
            let d = vec2(x, y) - center;

            if d.length() < horizon_px * 1.26 {
                continue;
            }
            if d.y.abs() < horizon_px * 0.72 && d.x.abs() < horizon_px * 4.5 {
                continue;
            }

            let tw = 0.55
                + 0.45
                    * ((self.sim_time * (0.7 + 2.0 * star.twinkle) + star.twinkle * 9.0).sin() * 0.5 + 0.5);
            let alpha = (0.11 + 0.36 * tw).min(0.56);
            draw_circle(
                x,
                y,
                star.size,
                Color::new(star.color.r, star.color.g, star.color.b, alpha),
            );
            if star.size > 1.5 {
                draw_circle(
                    x,
                    y,
                    star.size * 2.3,
                    Color::new(star.color.r, star.color.g, star.color.b, alpha * 0.14),
                );
            }
        }
    }

    fn draw_particles(&self) {
        let center = self.world_to_screen(Vec3::ZERO).map(|x| x.0);
        let horizon_px = match (
            self.world_to_screen(Vec3::ZERO),
            self.world_to_screen(vec3(EVENT_HORIZON, 0.0, 0.0)),
        ) {
            (Some((c, _)), Some((rim, _))) => (rim - c).length().max(5.0),
            _ => 0.0,
        };

        for p in &self.particles {
            let Some((head, depth)) = self.world_to_screen(p.pos) else {
                continue;
            };

            if let Some(c) = center {
                if (head - c).length() < horizon_px * 0.96 {
                    continue;
                }
            }

            let mut trail_2d = Vec::with_capacity(p.trail.len());
            for tp in &p.trail {
                if let Some((sp, _)) = self.world_to_screen(*tp) {
                    trail_2d.push(sp);
                }
            }

            let temp = (p.heat + (1.0 / (p.pos.length() - 0.8).max(0.22)) * 0.22).min(2.0);
            let (cool, hot, ionized) = match p.kind {
                MatterKind::Planet => (
                    Color::new(0.58, 0.68, 0.92, 1.0),
                    Color::new(0.98, 0.78, 0.52, 1.0),
                    Color::new(1.0, 0.94, 0.87, 1.0),
                ),
                MatterKind::Meteor => (
                    Color::new(1.0, 0.44, 0.16, 1.0),
                    Color::new(1.0, 0.78, 0.38, 1.0),
                    Color::new(1.0, 0.95, 0.86, 1.0),
                ),
                MatterKind::Rock => (
                    Color::new(0.7, 0.52, 0.42, 1.0),
                    Color::new(0.93, 0.72, 0.52, 1.0),
                    Color::new(0.98, 0.89, 0.75, 1.0),
                ),
                MatterKind::Gas => (
                    Color::new(0.55, 0.78, 1.0, 1.0),
                    Color::new(0.76, 0.92, 1.0, 1.0),
                    Color::new(0.98, 0.99, 1.0, 1.0),
                ),
            };
            let base = if temp < 1.0 {
                Self::color_lerp(cool, hot, temp)
            } else {
                Self::color_lerp(hot, ionized, temp - 1.0)
            };
            let highlight = Self::color_lerp(base, WHITE, 0.45);
            let twinkle =
                0.58 + 0.42 * ((self.sim_time * (2.5 + 5.0 * p.sparkle) + p.sparkle * 13.0).sin() * 0.5 + 0.5);

            if trail_2d.len() > 1 {
                let denom = (trail_2d.len() - 1) as f32;
                match p.kind {
                    MatterKind::Meteor => {
                        let start = trail_2d[0];
                        draw_line(
                            start.x,
                            start.y,
                            head.x,
                            head.y,
                            (0.7 + p.radius * 0.34) * twinkle,
                            Color::new(base.r, base.g, base.b, 0.36),
                        );
                        for i in 1..trail_2d.len() {
                            let a = trail_2d[i - 1];
                            let b = trail_2d[i];
                            let t = i as f32 / denom;
                            draw_line(
                                a.x,
                                a.y,
                                b.x,
                                b.y,
                                (0.8 + p.radius * 0.28) * (0.5 + 0.9 * t),
                                Color::new(highlight.r, highlight.g, highlight.b, 0.10 + 0.45 * t),
                            );
                        }
                    }
                    MatterKind::Gas => {
                        for i in 1..trail_2d.len() {
                            let b = trail_2d[i];
                            let t = i as f32 / denom;
                            let rr = (0.45 + p.radius * 0.16) * (0.8 + 1.25 * t);
                            draw_circle(
                                b.x,
                                b.y,
                                rr,
                                Color::new(base.r, base.g, base.b, 0.03 + 0.08 * t),
                            );
                        }
                    }
                    MatterKind::Planet | MatterKind::Rock => {
                        for i in 1..trail_2d.len() {
                            let a = trail_2d[i - 1];
                            let b = trail_2d[i];
                            let t = i as f32 / denom;
                            let alpha = match p.kind {
                                MatterKind::Planet => 0.03 + t * 0.16,
                                _ => 0.04 + t * 0.26,
                            };
                            draw_line(
                                a.x,
                                a.y,
                                b.x,
                                b.y,
                                (0.5 + p.radius * 0.2) * (0.55 + 0.45 * t),
                                Color::new(base.r, base.g, base.b, alpha),
                            );
                        }
                    }
                }
            }

            let depth_scale = (22.0 / depth).clamp(0.45, 1.75);
            let r = p.radius * depth_scale;

            match p.kind {
                MatterKind::Planet => {
                    draw_circle(
                        head.x,
                        head.y,
                        r * 2.0,
                        Color::new(base.r, base.g, base.b, 0.08 * twinkle),
                    );
                    draw_circle(head.x, head.y, r * 1.15, Color::new(base.r, base.g, base.b, 0.97));
                    draw_circle_lines(
                        head.x,
                        head.y,
                        r * 1.2,
                        (0.8 * depth_scale).clamp(0.3, 1.2),
                        Color::new(highlight.r, highlight.g, highlight.b, 0.58),
                    );
                    draw_circle(
                        head.x - r * 0.35,
                        head.y - r * 0.26,
                        r * 0.28,
                        Color::new(1.0, 0.98, 0.93, 0.46),
                    );
                }
                MatterKind::Meteor => {
                    let tail_dir = if trail_2d.len() > 1 {
                        (head - trail_2d[trail_2d.len() - 2]).normalize_or_zero()
                    } else {
                        vec2(1.0, 0.0)
                    };
                    let tail = head - tail_dir * (r * 5.4);
                    draw_line(
                        tail.x,
                        tail.y,
                        head.x,
                        head.y,
                        r * 1.4,
                        Color::new(base.r, base.g, base.b, 0.55),
                    );
                    Self::draw_particle_glow(head, r * 1.1, Color::new(highlight.r, highlight.g, highlight.b, 0.98));
                }
                MatterKind::Rock => {
                    Self::draw_particle_glow(head, r, Color::new(base.r, base.g, base.b, 0.94));
                    draw_circle(
                        head.x + r * 0.35,
                        head.y - r * 0.22,
                        r * 0.44,
                        Color::new(base.r * 0.7, base.g * 0.62, base.b * 0.55, 0.9),
                    );
                }
                MatterKind::Gas => {
                    let wobble = vec2(
                        (self.sim_time * 1.7 + p.sparkle * 9.0).sin(),
                        (self.sim_time * 2.4 + p.sparkle * 13.0).cos(),
                    ) * r
                        * 0.35;
                    draw_circle(
                        head.x + wobble.x,
                        head.y + wobble.y,
                        r * 2.7,
                        Color::new(base.r, base.g, base.b, 0.05 * twinkle),
                    );
                    draw_circle(
                        head.x - wobble.x * 0.5,
                        head.y - wobble.y * 0.5,
                        r * 1.9,
                        Color::new(base.r, base.g, base.b, 0.11 * twinkle),
                    );
                    draw_circle(head.x, head.y, r * 1.05, Color::new(highlight.r, highlight.g, highlight.b, 0.84));
                }
            }
        }

        for s in &self.hawking {
            let Some((sp, depth)) = self.world_to_screen(s.pos) else {
                continue;
            };
            let prev = self.world_to_screen(s.pos - s.vel * 0.055).map(|x| x.0).unwrap_or(sp);

            let alpha = s.life.clamp(0.0, 1.0);
            let depth_scale = (20.0 / depth).clamp(0.45, 1.6);
            let rr = s.radius * depth_scale;
            let c = Color::new(0.68, 0.87, 1.0, alpha);
            draw_line(prev.x, prev.y, sp.x, sp.y, rr * 1.4, Color::new(c.r, c.g, c.b, alpha * 0.7));
            Self::draw_particle_glow(sp, rr, c);
        }
    }

    fn handle_input(&mut self) {
        let dt = get_frame_time();
        self.hawking_sound_cooldown = (self.hawking_sound_cooldown - dt).max(0.0);

        let interacted = is_mouse_button_pressed(MouseButton::Left)
            || is_mouse_button_pressed(MouseButton::Right)
            || is_key_pressed(KeyCode::Space)
            || is_key_pressed(KeyCode::O)
            || is_key_pressed(KeyCode::B)
            || is_key_pressed(KeyCode::A)
            || is_key_pressed(KeyCode::P)
            || is_key_pressed(KeyCode::M)
            || is_key_pressed(KeyCode::T)
            || is_key_pressed(KeyCode::LeftBracket)
            || is_key_pressed(KeyCode::RightBracket);
        if interacted && !self.audio_started && !self.muted {
            self.start_ambient_audio();
        }

        if self.audio_started && !self.muted {
            if let Some(audio) = &self.audio {
                let proximity = ((34.0 - self.cam_dist) / 24.0).clamp(0.0, 1.0);
                let activity = (self.hawking.len() as f32 / 120.0).clamp(0.0, 1.0);
                let rumble_v = (0.26 + 0.58 * proximity).clamp(0.0, 1.0);
                let wind_v = (0.16 + 0.42 * proximity + 0.20 * activity).clamp(0.0, 1.0);
                set_sound_volume(&audio.rumble, rumble_v);
                set_sound_volume(&audio.wind, wind_v);
            }
        }

        if !self.paused {
            let step = (dt * self.time_scale).clamp(0.001, 0.05);
            self.sim_time += step;
            self.step_particles(step);
        }

        if is_mouse_button_down(MouseButton::Right) {
            let delta = mouse_delta_position();
            self.cam_yaw += delta.x * 0.005;
            self.cam_pitch = (self.cam_pitch - delta.y * 0.005).clamp(-1.2, 1.2);
        } else if self.auto_rotate && !self.paused {
            self.cam_yaw += dt * 0.06;
        }

        let (_, wheel) = mouse_wheel();
        if wheel.abs() > f32::EPSILON {
            self.cam_dist = (self.cam_dist * (1.0 - wheel * 0.08)).clamp(10.0, 45.0);
        }

        if is_key_pressed(KeyCode::Space) {
            self.add_particle_infall();
        }
        if is_key_pressed(KeyCode::O) {
            self.add_particle_orbit();
        }
        if is_key_pressed(KeyCode::B) {
            self.add_burst();
        }
        if is_key_pressed(KeyCode::A) {
            self.auto_rotate = !self.auto_rotate;
        }
        if is_key_pressed(KeyCode::P) {
            self.paused = !self.paused;
        }
        if is_key_pressed(KeyCode::M) {
            self.toggle_mute();
        }
        if is_key_pressed(KeyCode::T) {
            self.play_test_chirp();
        }
        if is_key_pressed(KeyCode::LeftBracket) {
            self.disk_intensity = (self.disk_intensity * 0.9).max(0.25);
        }
        if is_key_pressed(KeyCode::RightBracket) {
            self.disk_intensity = (self.disk_intensity * 1.1).min(3.0);
        }

        self.pulse = (self.pulse - dt * 0.9).max(0.0);
    }

    fn render_scene_pass(&mut self) {
        let w = self.targets.w as f32;
        let h = self.targets.h as f32;
        Self::begin_target(&self.targets.scene, w, h);

        self.scene_mat.set_uniform("iResolution", (w, h));
        self.scene_mat.set_uniform("iTime", self.sim_time);
        self.scene_mat.set_uniform("camYaw", self.cam_yaw);
        self.scene_mat.set_uniform("camPitch", self.cam_pitch);
        self.scene_mat.set_uniform("camDist", self.cam_dist);
        self.scene_mat
            .set_uniform("lensStrength", self.lens_strength);
        self.scene_mat
            .set_uniform("diskIntensity", self.disk_intensity);
        self.scene_mat.set_uniform("pulse", self.pulse);

        gl_use_material(&self.scene_mat);
        draw_rectangle(0.0, 0.0, w, h, WHITE);
        gl_use_default_material();
    }

    fn render_bright_pass(&mut self) {
        let w = self.targets.bw as f32;
        let h = self.targets.bh as f32;
        Self::begin_target(&self.targets.bright, w, h);

        self.bright_mat.set_uniform("threshold", self.threshold);
        gl_use_material(&self.bright_mat);
        Self::draw_fullscreen_texture(&self.targets.scene.texture, w, h);
        gl_use_default_material();
    }

    fn render_blur_passes(&mut self) -> Texture2D {
        let w = self.targets.bw as f32;
        let h = self.targets.bh as f32;

        let mut src = self.targets.bright.texture.clone();
        let mut horizontal = true;

        for _ in 0..(self.blur_passes * 2) {
            let dst = if horizontal {
                self.targets.blur_a.clone()
            } else {
                self.targets.blur_b.clone()
            };
            Self::begin_target(&dst, w, h);

            self.blur_mat.set_uniform("texelSize", (1.0 / w, 1.0 / h));
            self.blur_mat.set_uniform(
                "direction",
                if horizontal {
                    (1.0_f32, 0.0_f32)
                } else {
                    (0.0_f32, 1.0_f32)
                },
            );

            gl_use_material(&self.blur_mat);
            Self::draw_fullscreen_texture(&src, w, h);
            gl_use_default_material();

            src = dst.texture.clone();
            horizontal = !horizontal;
        }

        src
    }

    fn render_composite_pass(&mut self, bloom_tex: Texture2D) {
        set_default_camera();
        clear_background(BLACK);

        self.composite_mat.set_texture("BloomTex", bloom_tex);
        self.composite_mat
            .set_uniform("bloomStrength", self.bloom_strength);
        self.composite_mat.set_uniform("exposure", self.exposure);
        self.composite_mat.set_uniform("gamma", self.gamma);

        gl_use_material(&self.composite_mat);
        Self::draw_fullscreen_texture(
            &self.targets.scene.texture,
            self.targets.w as f32,
            self.targets.h as f32,
        );
        gl_use_default_material();
    }

    fn draw_ui(&mut self) {
        let panel = Rect::new(14.0, 14.0, 410.0, 430.0);
        draw_rectangle(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            Color::new(0.02, 0.03, 0.08, 0.76),
        );
        draw_rectangle_lines(
            panel.x,
            panel.y,
            panel.w,
            panel.h,
            1.2,
            Color::new(0.67, 0.77, 1.0, 0.3),
        );

        draw_text(
            "Interstellar-Style Black Hole",
            24.0,
            42.0,
            31.0,
            Color::new(0.96, 0.98, 1.0, 1.0),
        );
        let (planets, meteors, rocks, gases) = self.particle_mix_counts();
        draw_text(
            &format!(
                "Active {}  Swallowed {}  Hawking {}  FPS {}",
                self.particles.len(),
                self.swallowed,
                self.hawking.len(),
                get_fps()
            ),
            24.0,
            68.0,
            19.0,
            Color::new(0.72, 0.82, 0.95, 0.95),
        );
        draw_text(
            &format!(
                "Matter mix: Planets {}  Meteors {}  Rocks {}  Gas {}",
                planets, meteors, rocks, gases
            ),
            24.0,
            88.0,
            17.0,
            Color::new(0.78, 0.88, 1.0, 0.92),
        );
        draw_text(
            if self.audio.is_some() {
                if self.muted {
                    "Audio: READY (muted)"
                } else if self.audio_started {
                    "Audio: READY"
                } else {
                    "Audio: READY (click or press key)"
                }
            } else {
                "Audio: UNAVAILABLE"
            },
            24.0,
            104.0,
            16.0,
            Color::new(0.82, 0.9, 1.0, 0.9),
        );

        if Self::button(
            Rect::new(24.0, 116.0, 388.0, 36.0),
            "Add Particle (Infall)",
            true,
        ) {
            self.add_particle_infall();
        }

        if Self::button(
            Rect::new(24.0, 158.0, 388.0, 36.0),
            "Add Particle (Orbit)",
            false,
        ) {
            self.add_particle_orbit();
        }

        if Self::button(Rect::new(24.0, 200.0, 188.0, 34.0), "Burst +42", false) {
            self.add_burst();
        }
        if Self::button(
            Rect::new(224.0, 200.0, 188.0, 34.0),
            if self.paused { "Resume" } else { "Pause" },
            false,
        ) {
            self.paused = !self.paused;
        }

        if Self::button(
            Rect::new(24.0, 240.0, 188.0, 34.0),
            if self.auto_rotate {
                "Auto Cam: ON"
            } else {
                "Auto Cam: OFF"
            },
            false,
        ) {
            self.auto_rotate = !self.auto_rotate;
        }
        if Self::button(Rect::new(224.0, 240.0, 188.0, 34.0), "Lens +", false) {
            self.lens_strength = (self.lens_strength + 0.06).min(1.8);
        }

        if Self::button(Rect::new(24.0, 280.0, 188.0, 34.0), "Lens -", false) {
            self.lens_strength = (self.lens_strength - 0.06).max(0.15);
        }
        if Self::button(Rect::new(224.0, 280.0, 188.0, 34.0), "Bloom +", false) {
            self.bloom_strength = (self.bloom_strength + 0.05).min(1.4);
        }

        if Self::button(Rect::new(24.0, 320.0, 188.0, 34.0), "Bloom -", false) {
            self.bloom_strength = (self.bloom_strength - 0.05).max(0.05);
        }
        if Self::button(Rect::new(224.0, 320.0, 188.0, 34.0), "Blur +", false) {
            self.blur_passes = (self.blur_passes + 1).min(8);
        }

        if Self::button(Rect::new(24.0, 360.0, 188.0, 34.0), "Blur -", false) {
            self.blur_passes = self.blur_passes.saturating_sub(1).max(1);
        }
        if Self::button(
            Rect::new(224.0, 360.0, 188.0, 34.0),
            if self.audio.is_none() {
                "Sound: N/A"
            } else if self.muted {
                "Sound: OFF"
            } else {
                "Sound: ON"
            },
            false,
        ) {
            if self.audio.is_some() {
                self.toggle_mute();
            }
        }

        draw_rectangle(
            20.0,
            396.0,
            398.0,
            42.0,
            Color::new(0.03, 0.05, 0.11, 0.85),
        );
        draw_rectangle_lines(
            20.0,
            396.0,
            398.0,
            42.0,
            1.0,
            Color::new(0.7, 0.8, 1.0, 0.22),
        );
        draw_text(
            "Keys: Space infall | O orbit | B burst | T test",
            24.0,
            414.0,
            14.0,
            Color::new(0.76, 0.83, 0.95, 0.95),
        );
        draw_text(
            "A auto-cam | P pause | M mute | [ ] disk",
            24.0,
            430.0,
            14.0,
            Color::new(0.76, 0.83, 0.95, 0.95),
        );
    }

    fn frame(&mut self) {
        self.ensure_targets();
        self.handle_input();
        self.render_scene_pass();
        self.render_bright_pass();
        let bloom_tex = self.render_blur_passes();
        self.render_composite_pass(bloom_tex);
        self.draw_space_backdrop();
        self.draw_particles();
        self.draw_ui();
    }
}

fn window_conf() -> Conf {
    let sample_count = if cfg!(target_arch = "wasm32") { 1 } else { 4 };
    let mut conf = Conf {
        window_title: "Rust Black Hole Shader".to_owned(),
        window_width: 1600,
        window_height: 900,
        sample_count,
        high_dpi: true,
        ..Default::default()
    };

    if cfg!(target_arch = "wasm32") {
        conf.platform.webgl_version = macroquad::miniquad::conf::WebGLVersion::WebGL2;
    }

    conf
}

#[macroquad::main(window_conf)]
async fn main() {
    let scene_mat = load_material(
        ShaderSource::Glsl {
            vertex: FULLSCREEN_VERTEX,
            fragment: SCENE_FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("iResolution", UniformType::Float2),
                UniformDesc::new("iTime", UniformType::Float1),
                UniformDesc::new("camYaw", UniformType::Float1),
                UniformDesc::new("camPitch", UniformType::Float1),
                UniformDesc::new("camDist", UniformType::Float1),
                UniformDesc::new("lensStrength", UniformType::Float1),
                UniformDesc::new("diskIntensity", UniformType::Float1),
                UniformDesc::new("pulse", UniformType::Float1),
            ],
            ..Default::default()
        },
    )
    .expect("failed to create scene material");

    let bright_mat = load_material(
        ShaderSource::Glsl {
            vertex: FULLSCREEN_VERTEX,
            fragment: BRIGHT_FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![UniformDesc::new("threshold", UniformType::Float1)],
            ..Default::default()
        },
    )
    .expect("failed to create bright-pass material");

    let blur_mat = load_material(
        ShaderSource::Glsl {
            vertex: FULLSCREEN_VERTEX,
            fragment: BLUR_FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("texelSize", UniformType::Float2),
                UniformDesc::new("direction", UniformType::Float2),
            ],
            ..Default::default()
        },
    )
    .expect("failed to create blur material");

    let composite_mat = load_material(
        ShaderSource::Glsl {
            vertex: FULLSCREEN_VERTEX,
            fragment: COMPOSITE_FRAGMENT,
        },
        MaterialParams {
            uniforms: vec![
                UniformDesc::new("bloomStrength", UniformType::Float1),
                UniformDesc::new("exposure", UniformType::Float1),
                UniformDesc::new("gamma", UniformType::Float1),
            ],
            textures: vec!["BloomTex".to_string()],
            ..Default::default()
        },
    )
    .expect("failed to create composite material");

    let audio = load_audio_bank().await;
    let mut app = App::new(scene_mat, bright_mat, blur_mat, composite_mat, audio);

    loop {
        app.frame();
        next_frame().await;
    }
}
