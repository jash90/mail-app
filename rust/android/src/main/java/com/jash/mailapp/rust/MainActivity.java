package com.jash.mailapp.rust;

import android.content.Intent;
import android.content.res.Configuration;
import android.net.Uri;
import android.os.Bundle;
import android.os.Process;
import android.util.Log;
import android.view.KeyEvent;
import android.view.View;
import android.view.ViewGroup;
import androidx.activity.OnBackPressedCallback;
import androidx.core.graphics.Insets;
import androidx.core.view.ViewCompat;
import androidx.core.view.WindowInsetsCompat;
import com.google.androidgamesdk.GameActivity;

/** The window: a surface that native code draws on, and above it the page of a mail. */
public final class MainActivity extends GameActivity {
    /**
     * All running calls of a process share one megabyte. A link that does not fit ends the app,
     * and one that just fits leaves the system without an app in front.
     */
    private static final int LONGEST_LINK = 100_000;

    private PageView page;

    /** Closes what is open. False if nothing is. */
    private static native boolean back();

    static native void followLink(String url);

    /** The process of the page died. Native code loads the page again. */
    static native void pageLost();

    /** Lets {@code android_main} return, which GameActivity waits for when it is destroyed. */
    private static native void close();

    @Override
    protected void onCreate(Bundle state) {
        super.onCreate(state);
        View content = findViewById(android.R.id.content);
        ViewCompat.setOnApplyWindowInsetsListener(content, (view, insets) -> {
            Insets edges = insets.getInsets(WindowInsetsCompat.Type.systemBars()
                    | WindowInsetsCompat.Type.displayCutout()
                    | WindowInsetsCompat.Type.ime());
            view.setPadding(edges.left, edges.top, edges.right, edges.bottom);
            return insets;
        });
        getOnBackPressedDispatcher().addCallback(this, new OnBackPressedCallback(true) {
            @Override
            public void handleOnBackPressed() {
                if (!back()) {
                    moveTaskToBack(true);
                }
            }
        });
    }

    @Override
    public void onConfigurationChanged(Configuration config) {
        super.onConfigurationChanged(config);
        if (page != null) {
            page.setFontScale(config.fontScale);
        }
    }

    @Override
    protected void onDestroy() {
        close();
        super.onDestroy();
        // winit makes one event loop per process, so the next activity needs another process.
        Process.killProcess(Process.myPid());
    }

    // Before Android 16 Back comes as a key, and GameActivity hands every key to native
    // code, so that it would never reach the callback above.
    @Override
    public boolean dispatchKeyEvent(KeyEvent event) {
        if (event.getKeyCode() != KeyEvent.KEYCODE_BACK) {
            return super.dispatchKeyEvent(event);
        }
        if (event.getAction() == KeyEvent.ACTION_UP && !event.isCanceled()) {
            getOnBackPressedDispatcher().onBackPressed();
        }
        return true;
    }

    // Native code calls the methods below from its own thread.

    /** Creates the web view, hidden. False if this phone has none that can show a page. */
    boolean openPage() {
        if (!PageView.isSupported()) {
            return false;
        }
        runOnUiThread(() -> {
            page = new PageView(this);
            ((ViewGroup) mSurfaceView.getParent()).addView(page, 0, 0);
            // Starts the engine, so that the first mail need not wait for it.
            page.load("");
        });
        return true;
    }

    void loadPage(String html) {
        runOnUiThread(() -> page.load(html));
    }

    /** In pixels, from the corner of the surface. */
    void placePage(int left, int top, int width, int height) {
        runOnUiThread(() -> page.place(left, top, width, height));
    }

    /** Hides the page and gives the keyboard back to the surface. */
    void hidePage() {
        runOnUiThread(() -> {
            page.setVisibility(View.INVISIBLE);
            mSurfaceView.requestFocus();
        });
    }

    /**
     * While a model is downloaded or writes. Since Android 15 an app loses the network a few
     * seconds after its screen has turned off, long before a file of this size is there.
     */
    void keepScreenOn(boolean on) {
        runOnUiThread(() -> mSurfaceView.setKeepScreenOn(on));
    }

    void openUrl(String url) {
        if (url.length() > LONGEST_LINK) {
            Log.w("Mail", "a link of " + url.length() + " characters was not opened");
            return;
        }
        Uri uri = Uri.parse(url).normalizeScheme();
        Intent intent = new Intent(Intent.ACTION_VIEW, uri)
                .addCategory(Intent.CATEGORY_BROWSABLE)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK);
        runOnUiThread(() -> {
            try {
                startActivity(intent);
            } catch (RuntimeException e) {
                // There may be no app for it, or one that lets nobody in.
                Log.w("Mail", "a link with " + uri.getScheme() + " was not opened: " + e);
            }
        });
    }
}
