package com.chikuapps.game.flappygun;

import androidx.annotation.Keep;

/**
 * JNI bridge between Rust (src/platform.rs) and Java for generic platform
 * actions (privacy policy link, future OS-level helpers).
 * All methods are implemented natively in Rust.
 */
@Keep
public class PlatformNative {

    /** Rust -> Java command queue poll. Returns 0 (none) or 1 (open privacy policy). */
    public native static int takeCommand();
}
