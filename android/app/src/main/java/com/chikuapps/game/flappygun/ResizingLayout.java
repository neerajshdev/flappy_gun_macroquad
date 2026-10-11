package com.chikuapps.game.flappygun;

import android.content.Context;
import android.graphics.Color;
import android.graphics.Insets;
import android.os.Build;
import android.view.View;
import android.view.WindowInsets;
import android.widget.LinearLayout;

import androidx.annotation.NonNull;

public class ResizingLayout extends LinearLayout implements View.OnApplyWindowInsetsListener {

    public ResizingLayout(Context context) {
        super(context);
        // When viewing in landscape mode with keyboard shown, fill negative space with black
        setBackgroundColor(Color.BLACK);
        setOnApplyWindowInsetsListener(this);
    }

    @NonNull
    @Override
    public WindowInsets onApplyWindowInsets(@NonNull View v, @NonNull WindowInsets insets) {
        if (Build.VERSION.SDK_INT >= 30) {
            Insets imeInsets = insets.getInsets(WindowInsets.Type.ime());
            int bottomPadding = 0;
            if (imeInsets.bottom > 0) {
                bottomPadding = imeInsets.bottom;
            }

            v.setPadding(0, 0, 0, bottomPadding);
        }
        return insets;
    }
}
