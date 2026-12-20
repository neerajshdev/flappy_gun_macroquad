package com.chikuapps.game.flappygun;

import android.app.Activity;
import android.content.ActivityNotFoundException;
import android.content.Intent;
import android.net.Uri;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

/**
 * Handles generic platform actions requested from Rust (src/platform.rs) via
 * the PlatformNative command queue (same polled-queue pattern as AdManager).
 * Currently: opens the in-app Privacy Policy URL in the system browser
 * (GDPR/CCPA disclosure requirement — monetization spec §6.1).
 */
public class PlatformManager {

    private static final String TAG = "FlappyGunPlatform";
    /** Must match PRIVACY_POLICY_URL in src/platform.rs — keep in sync. */
    private static final String PRIVACY_POLICY_URL = "https://www.chikuapps.com/privacy/flappygun";
    private static final long POLL_INTERVAL_MS = 100L;

    // Command codes shared with src/platform.rs
    private static final int CMD_NONE = 0;
    private static final int CMD_OPEN_PRIVACY_POLICY = 1;

    private static PlatformManager instance;

    private final Activity activity;
    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private boolean initialized = false;

    private PlatformManager(Activity activity) {
        this.activity = activity;
    }

    /** Initialize once from MainActivity.onCreate. */
    public static void init(Activity activity) {
        if (instance == null) {
            instance = new PlatformManager(activity);
        }
        instance.startPolling();
    }

    private void startPolling() {
        if (initialized) {
            return;
        }
        initialized = true;
        mainHandler.postDelayed(new Runnable() {
            @Override
            public void run() {
                pollCommands();
                mainHandler.postDelayed(this, POLL_INTERVAL_MS);
            }
        }, POLL_INTERVAL_MS);
    }

    private void pollCommands() {
        int cmd;
        while ((cmd = PlatformNative.takeCommand()) != CMD_NONE) {
            if (cmd == CMD_OPEN_PRIVACY_POLICY) {
                openPrivacyPolicy();
            }
        }
    }

    private void openPrivacyPolicy() {
        try {
            activity.startActivity(new Intent(Intent.ACTION_VIEW, Uri.parse(PRIVACY_POLICY_URL)));
        } catch (ActivityNotFoundException e) {
            Log.e(TAG, "No browser available to open privacy policy URL", e);
        }
    }
}
