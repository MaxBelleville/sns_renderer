const CONSTS: &str = include_str!("../shaders/consts.wesl");

fn declaration_body<'a>(source: &'a str, declaration: &str) -> &'a str {
    let start = source
        .find(declaration)
        .unwrap_or_else(|| panic!("missing declaration: {declaration}"));
    let body = &source[start..];
    &body[..body
        .find(");")
        .unwrap_or_else(|| panic!("unterminated declaration: {declaration}"))]
}

fn parse_vec3_u32_array(source: &str, declaration: &str) -> Vec<[i32; 3]> {
    declaration_body(source, declaration)
        .split("vec3<u32>(")
        .skip(1)
        .map(|vector| {
            let components = vector
                .split(')')
                .next()
                .expect("vec3<u32> has no closing parenthesis")
                .split(',')
                .map(|component| {
                    component
                        .trim()
                        .trim_end_matches('u')
                        .parse()
                        .expect("vec3<u32> component is not an integer")
                })
                .collect::<Vec<i32>>();
            components
                .try_into()
                .expect("vec3<u32> must have three components")
        })
        .collect()
}

fn parse_vec3_f32_array(source: &str, declaration: &str) -> Vec<[f32; 3]> {
    declaration_body(source, declaration)
        .split("vec3<f32>(")
        .skip(1)
        .map(|vector| {
            let components = vector
                .split(')')
                .next()
                .expect("vec3<f32> has no closing parenthesis")
                .split(',')
                .map(|component| {
                    component
                        .trim()
                        .parse()
                        .expect("vec3<f32> component is not a float")
                })
                .collect::<Vec<f32>>();
            components
                .try_into()
                .expect("vec3<f32> must have three components")
        })
        .collect()
}

fn parse_face_corner_indices(source: &str) -> Vec<usize> {
    declaration_body(source, "const FACES_CORNERS =")
        .split("CUBE_CORNERS[")
        .skip(1)
        .map(|corner| {
            corner
                .split(']')
                .next()
                .expect("corner reference has no closing bracket")
                .parse()
                .expect("corner reference is not an index")
        })
        .collect()
}

fn subtract(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn cross(a: [i32; 3], b: [i32; 3]) -> [i32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[test]
fn face_corner_groups_form_outward_wound_quads() {
    let corners = parse_vec3_u32_array(CONSTS, "const CUBE_CORNERS =");
    let face_corners = parse_face_corner_indices(CONSTS);
    let face_normals = parse_vec3_f32_array(CONSTS, "const FACES_NORMAL =");

    assert_eq!(corners.len(), 8);
    assert_eq!(face_corners.len(), 24);
    assert_eq!(face_normals.len(), 6);

    for (face_index, (face_indices, normal)) in
        face_corners.chunks_exact(4).zip(face_normals).enumerate()
    {
        let points: [[i32; 3]; 4] = face_indices
            .iter()
            .map(|corner_index| {
                *corners
                    .get(*corner_index)
                    .unwrap_or_else(|| panic!("face {face_index} references missing corner"))
            })
            .collect::<Vec<_>>()
            .try_into()
            .expect("each face must have four corners");
        let axis = normal
            .iter()
            .position(|component| component.abs() > 0.5)
            .expect("face normal must be axis-aligned");

        assert!(
            points.iter().all(|point| point[axis] == points[0][axis]),
            "face {face_index} corners are not planar: {points:?}"
        );

        for edge_index in 0..4 {
            let edge = subtract(points[(edge_index + 1) % 4], points[edge_index]);
            let length_squared = edge
                .iter()
                .map(|component| component * component)
                .sum::<i32>();
            assert_eq!(
                length_squared, 1,
                "face {face_index} corners do not trace the quad perimeter: {points:?}"
            );
        }

        for triangle in [[0, 1, 2], [0, 2, 3]] {
            let first = subtract(points[triangle[1]], points[triangle[0]]);
            let second = subtract(points[triangle[2]], points[triangle[0]]);
            let winding = cross(first, second);
            let orientation = winding
                .iter()
                .zip(normal)
                .map(|(component, normal)| *component as f32 * normal)
                .sum::<f32>();
            assert!(
                orientation > 0.0,
                "face {face_index} triangle winding does not point outward: {points:?}"
            );
        }
    }
}
