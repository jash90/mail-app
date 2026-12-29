package com.jash.mailapp.rust;

import android.content.Context;
import android.content.pm.PackageInfo;
import android.graphics.Color;
import android.view.Gravity;
import android.webkit.RenderProcessGoneDetail;
import android.webkit.WebResourceRequest;
import android.webkit.WebSettings;
import android.webkit.WebView;
import android.webkit.WebViewClient;
import android.widget.FrameLayout;

/** The page of a mail: its place in the window, and in it a web view that runs no scripts. */
final class PageView extends FrameLayout {
    /** The first web view that reads shadow trees from markup. Older ones show no mail in them. */
    private static final int FIRST_VERSION = 111;

    /** Null until the first page, and from the death of its process to the next page. */
    private WebView web;

    PageView(Context context) {
        super(context);
        setVisibility(INVISIBLE);
    }

    static boolean isSupported() {
        PackageInfo info = WebView.getCurrentWebViewPackage();
        if (info == null || info.versionName == null) {
            return false;
        }
        try {
            return Integer.parseInt(info.versionName.split("\\.")[0]) >= FIRST_VERSION;
        } catch (NumberFormatException e) {
            return false;
        }
    }

    void load(String html) {
        if (web == null) {
            web = createWebView();
            addView(web);
        }
        web.loadDataWithBaseURL(null, html, "text/html", "UTF-8", null);
    }

    void place(int left, int top, int width, int height) {
        LayoutParams area = new LayoutParams(width, height, Gravity.LEFT | Gravity.TOP);
        area.leftMargin = left;
        area.topMargin = top;
        setLayoutParams(area);
        setVisibility(VISIBLE);
    }

    /** The text follows the font size of the system. A web view reads it only when it is made. */
    void setFontScale(float scale) {
        if (web != null) {
            web.getSettings().setTextZoom(Math.round(100 * scale));
        }
    }

    private WebView createWebView() {
        WebView web = new WebView(getContext());
        web.setBackgroundColor(Color.BLACK);
        web.setWebViewClient(new Client());
        WebSettings settings = web.getSettings();
        settings.setJavaScriptEnabled(false);
        settings.setAllowFileAccess(false);
        settings.setAllowContentAccess(false);
        settings.setSupportZoom(false);
        return web;
    }

    private final class Client extends WebViewClient {
        /** Nothing opens in the page itself, and nothing at all without a touch of the user. */
        @Override
        public boolean shouldOverrideUrlLoading(WebView view, WebResourceRequest request) {
            if (request.hasGesture()) {
                MainActivity.followLink(request.getUrl().toString());
            }
            return true;
        }

        /** The history would keep the text of the last fifty pages in memory. */
        @Override
        public void onPageFinished(WebView view, String url) {
            view.clearHistory();
        }

        /** Without an answer of true the app would die with the process of the page. */
        @Override
        public boolean onRenderProcessGone(WebView view, RenderProcessGoneDetail detail) {
            removeView(view);
            view.destroy();
            web = null;
            MainActivity.pageLost();
            return true;
        }
    }
}
