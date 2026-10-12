package com.chikuapps.game.flappygun;

import androidx.annotation.Keep;

/**
 * JNI bridge between Rust (src/ads.rs) and Java for the rewarded-ad revive flow.
 * All methods are implemented natively in Rust.
 */
@Keep
public class AdNative {

    /** Rust -> Java command queue poll. Returns 0 (none), 1 (cache), or 2 (show). */
    public native static int takeCommand();

    // Java -> Rust rewarded-ad callbacks.
    public native static void onRewardCached();
    public native static void onRewardShown();
    public native static void onRewardEarned();
    public native static void onRewardDismissedEarly();
    public native static void onRewardUnavailable();
}
