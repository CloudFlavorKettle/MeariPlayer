/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.res.Resources;
import android.view.ContextThemeWrapper;
import java.util.WeakHashMap;

/** Context마다 걸린 테마를 쥐고 있는 곳. 런타임(Rust)이 여기에 묻는다. */
public final class Themes {
    private static final WeakHashMap<Context, Resources.Theme> THEMES =
            new WeakHashMap<Context, Resources.Theme>();
    /** 지금 getTheme()을 묻고 있는 Context들 (끝없이 되묻지 않게). */
    private static final java.util.ArrayList<Context> ASKING = new java.util.ArrayList<Context>();

    private Themes() {
    }

    /** 그 Context의 테마. 처음 물을 때 만든다. */
    public static Resources.Theme of(Context context) {
        Resources.Theme theme = THEMES.get(context);
        // 앱이 가져온 Context 껍데기(AppCompat의 ContextThemeWrapper 등)는 테마를 스스로 만들어
        // getTheme()으로 내준다. 그것이 있으면 그것이 그 Context의 테마다. 묻는 동안 다시
        // 이리로 들어오면(껍데기가 getTheme을 재정의하지 않았을 때) 아래에서 만들어 준다.
        if (theme == null && context instanceof ContextWrapper
                && !(context instanceof ContextThemeWrapper)
                && !(context instanceof android.app.Activity)
                && !(context instanceof android.app.Application)
                && !ASKING.contains(context)) {
            ASKING.add(context);
            try {
                Resources.Theme own = context.getTheme();
                if (own != null) {
                    return own;
                }
            } finally {
                ASKING.remove(context);
            }
        }
        if (theme == null) {
            theme = context.getResources().newTheme();
            if (context instanceof ContextThemeWrapper) {
                // 감싼 Context의 테마 위에 자기 스타일을 덧입힌다.
                Context base = ((ContextWrapper) context).getBaseContext();
                if (base != null) {
                    theme.setTo(of(base));
                }
                theme.applyStyle(((ContextThemeWrapper) context).getThemeResId(), true);
            } else if (context instanceof ContextWrapper
                    && !(context instanceof android.app.Activity)
                    && ((ContextWrapper) context).getBaseContext() != null
                    && ((ContextWrapper) context).getBaseContext() != context) {
                theme.setTo(of(((ContextWrapper) context).getBaseContext()));
            } else {
                theme.applyStyle(Host.manifestTheme(context), true);
            }
            THEMES.put(context, theme);
        }
        return theme;
    }

    /** `Context.setTheme`: 지금까지의 것을 버리고 그 스타일로 다시 시작한다. */
    public static void set(Context context, int style) {
        Resources.Theme theme = context.getResources().newTheme();
        theme.applyStyle(style, true);
        THEMES.put(context, theme);
    }
}
