void main() {
    // Sweep HSV hue once at full saturation and value for every RGB colormap.
    float h = v_tex_coord.x * 6.0;
    vec3 rgb = clamp(vec3(abs(h - 3.0) - 1.0, 2.0 - abs(h - 2.0), 2.0 - abs(h - 4.0)), 0.0, 1.0);
    frag_color = vec4(colormap(rgb), 1.0);
}
