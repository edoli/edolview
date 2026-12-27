float encode_srgb(float v) {
    if (v <= 0.0031308) {
        return 12.92 * v;
    }
    return 1.055 * pow(v, 1.0 / 2.4) - 0.055;
}

vec3 colormap(vec3 t) {
    return vec3(encode_srgb(t.r), encode_srgb(t.g), encode_srgb(t.b));
}
