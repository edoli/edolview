vec3 colormap(vec3 t) {
    // Missing components may have been shifted by the display controls.
    if (u_channel_count == 1) {
        return vec3(abs(t.x));
    }
    return vec3(u_channel_count == 2 ? length(t.xy) : length(t));
}
