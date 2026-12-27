vec3 colormap(vec3 t) {
    // Match the Mono warning colors. Non-finite channels take priority.
    if (any(isnan(t))) {
        return vec3(1.0, 0.0, 1.0);
    }
    if (any(isinf(t))) {
        float high = max(t.r, max(t.g, t.b));
        return isinf(high) && high > 0.0 ? vec3(1.0, 1.0, 0.0) : vec3(0.0, 1.0, 1.0);
    }
    if (any(lessThan(t, vec3(0.0)))) {
        return vec3(0.0, 0.0, 1.0);
    }
    if (any(greaterThan(t, vec3(1.0)))) {
        return vec3(1.0, 0.0, 0.0);
    }
    return t;
}
