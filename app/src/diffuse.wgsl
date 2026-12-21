// UNAvatar fs_lit diffuse terms. Inputs are linear RGB, with direct light already corrected.
fn avatar_diffuse(albedo:vec3f, ambient:vec3f, direct:vec3f, ndl:f32)->vec3f {
 return albedo*(0.57*ambient+0.8*max(ndl,0.)*direct);
}
