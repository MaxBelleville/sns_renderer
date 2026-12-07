/// π
const PI: f32 = 3.141592653589793;
/// 2π
const PI_2: f32 = 6.283185307179586;
/// π/2
const HALF_PI: f32 = 1.57079632679;
/// π/3
const FRAC_PI_3: f32 = 1.0471975512;
/// exp(1)
const E: f32 = 2.718281828459045;

const EPSILON: f32 = 1e-6;

const FAR = 1e30;

const U32_MAX: u32 = 0xffffffffu;


// Faces ----------------------------------------------

const FACES_NORMAL = array<vec3<f32>, 6u>(
    vec3<f32>(1.0, 0.0, 0.0),
    vec3<f32>(-1.0, 0.0, 0.0),
    vec3<f32>(0.0, 1.0, 0.0),
    vec3<f32>(0.0, -1.0, 0.0),
    vec3<f32>(0.0, 0.0, 1.0),
    vec3<f32>(0.0, 0.0, -1.0),
);


const FACES_DIR = array<vec3<i32>, 6u>(
    vec3<i32>(1, 0, 0),
    vec3<i32>(-1, 0, 0),
    vec3<i32>(0, 1, 0),
    vec3<i32>(0, -1, 0),
    vec3<i32>(0, 0, 1),
    vec3<i32>(0, 0, -1),
);

const CUBE_CORNERS = array<vec3<u32>, 8>(
    vec3<u32>(0u, 0u, 0u), // 0 bottom-left-back
    vec3<u32>(1u, 0u, 0u), // 1 bottom-right-back
    vec3<u32>(0u, 1u, 0u), // 2 bottom-left-front
    vec3<u32>(1u, 1u, 0u), // 3 bottom-right-front
    vec3<u32>(0u, 0u, 1u), // 4 top-left-back
    vec3<u32>(1u, 0u, 1u), // 5 top-right-back
    vec3<u32>(0u, 1u, 1u), // 6 top-left-front
    vec3<u32>(1u, 1u, 1u), // 7 top-right-front
);

const FACES_CORNERS = array<vec3<u32>, 24u>(
    // +x [corners for right]
    CUBE_CORNERS[5], CUBE_CORNERS[1], CUBE_CORNERS[3], CUBE_CORNERS[7],
    // -x [corners for left]
    CUBE_CORNERS[0], CUBE_CORNERS[4], CUBE_CORNERS[6], CUBE_CORNERS[2],
    // +y [corners for top]
    CUBE_CORNERS[2], CUBE_CORNERS[6], CUBE_CORNERS[7], CUBE_CORNERS[3],
    // -y [corners for bottom]
    CUBE_CORNERS[0], CUBE_CORNERS[1], CUBE_CORNERS[5], CUBE_CORNERS[4],
    // +z [corners for front]
    CUBE_CORNERS[4], CUBE_CORNERS[5], CUBE_CORNERS[7], CUBE_CORNERS[6],
    // -z [corners for back]
    CUBE_CORNERS[3], CUBE_CORNERS[1], CUBE_CORNERS[0], CUBE_CORNERS[2],
);
