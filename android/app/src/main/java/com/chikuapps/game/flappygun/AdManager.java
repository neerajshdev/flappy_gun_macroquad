package com.chikuapps.game.flappygun;

import android.app.Activity;
import android.content.pm.ApplicationInfo;
import android.os.Handler;
import android.os.Looper;
import android.util.Log;

import com.appodeal.ads.Appodeal;
import com.appodeal.ads.RewardedVideoCallbacks;
import com.appodeal.ads.utils.Log.LogLevel;

/**
 * Singleton wrapper around the Appodeal SDK for FlappyGun's rewarded-ad revive flow.
 * Rewarded video only — no banners or interstitials (monetization spec §1).
 *
 * Debug builds enable Appodeal test mode (100% fill-rate test ads with verbose
 * SDK logging); only release builds request real ads.
 *
 * Bridges to Rust via {@link AdNative}:
 *   - Rust -> Java: polled command queue (takeCommand): 1 = cache, 2 = show.
 *   - Java -> Rust: rewarded callbacks forward to AdNative.onReward*().
 */
public class AdManager {

    private static final String TAG = "FlappyGunAds";
    private static final String PLACEMENT_REVIVE = "revive";
    private static final long POLL_INTERVAL_MS = 100L;
    private static final long AD_REFETCH_TIMEOUT_MS = 2000L;

    // Command codes shared with src/ads.rs
    private static final int CMD_NONE = 0;
    private static final int CMD_CACHE = 1;
    private static final int CMD_SHOW = 2;
    private static final String APPODEAL_APP_KEY = "258057aab4822ebdc9f68f9e20026f0ce020a8e47d586386";

    private static AdManager instance;

    private final Activity activity;
    private final Handler mainHandler = new Handler(Looper.getMainLooper());
    private boolean initialized = false;

    private AdManager(Activity activity) {
        this.activity = activity;
    }

    /** Initialize once from MainActivity.onCreate. */
    public static void init(Activity activity) {
        if (instance == null) {
            instance = new AdManager(activity);
        }
        instance.initialize();
    }

    public static AdManager getInstance() {
        return instance;
    }

    private void initialize() {
        if (initialized) {
            return;
        }

        // Debug builds serve Appodeal test ads (100% fill rate, near-instant loads)
        // with verbose SDK logging; only release builds request real ads.
        boolean isTestMode = (activity.getApplicationInfo().flags & ApplicationInfo.FLAG_DEBUGGABLE) != 0;
        if (isTestMode) {
            Appodeal.setTesting(true);
            Appodeal.setLogLevel(LogLevel.verbose);
        }

        Appodeal.setRewardedVideoCallbacks(new RewardedVideoCallbacks() {
            @Override
            public void onRewardedVideoLoaded(boolean isPrecache) {
                AdNative.onRewardCached();
            }

            @Override
            public void onRewardedVideoFailedToLoad() {
                AdNative.onRewardUnavailable();
            }

            @Override
            public void onRewardedVideoShown() {
                AdNative.onRewardShown();
            }

            @Override
            public void onRewardedVideoShowFailed() {
                AdNative.onRewardUnavailable();
            }

            @Override
            public void onRewardedVideoClicked() {
                // No-op for the revive flow.
            }

            @Override
            public void onRewardedVideoFinished(double amount, String name) {
                AdNative.onRewardEarned();
            }

            @Override
            public void onRewardedVideoClosed(boolean finished) {
                if (!finished) {
                    AdNative.onRewardDismissedEarly();
                }
            }

            @Override
            public void onRewardedVideoExpired() {
                AdNative.onRewardUnavailable();
            }
        });

        // Rewarded video only. Stack Consent Manager auto-handles GDPR consent in the EEA.
        Appodeal.initialize(activity, APPODEAL_APP_KEY, Appodeal.REWARDED_VIDEO);
        initialized = true;

        startPolling();
        Log.i(TAG, "Appodeal initialized (rewarded video only, test mode: " + isTestMode + ")");
    }

    private void startPolling() {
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
        while ((cmd = AdNative.takeCommand()) != CMD_NONE) {
            if (cmd == CMD_CACHE) {
                cacheRewarded();
            } else if (cmd == CMD_SHOW) {
                showRewarded();
            }
        }
    }

    private void cacheRewarded() {
        if (!initialized) return;
        Appodeal.cache(activity, Appodeal.REWARDED_VIDEO);
    }

    private void showRewarded() {
        if (!initialized) {
            AdNative.onRewardUnavailable();
            return;
        }
        if (Appodeal.isLoaded(Appodeal.REWARDED_VIDEO)) {
            Appodeal.show(activity, Appodeal.REWARDED_VIDEO, PLACEMENT_REVIVE);
        } else {
            // Retry once after a short timeout so a pending cache can complete.
            cacheRewarded();
            mainHandler.postDelayed(new Runnable() {
                @Override
                public void run() {
                    if (Appodeal.isLoaded(Appodeal.REWARDED_VIDEO)) {
                        Appodeal.show(activity, Appodeal.REWARDED_VIDEO, PLACEMENT_REVIVE);
                    } else {
                        AdNative.onRewardUnavailable();
                    }
                }
            }, AD_REFETCH_TIMEOUT_MS);
        }
    }
}
