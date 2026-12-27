vec3 colormap(vec3 t) {
    // Use the same X and Y components as flow.glsl, with (1, 1) at white.
    return vec3(length(t.xy) / sqrt(2.0));
}
