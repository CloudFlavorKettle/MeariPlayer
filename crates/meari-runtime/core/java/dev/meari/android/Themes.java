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

    /** 껍데기 Context가 감싼 Context (ContextWrapper의 생성자와 attachBaseContext가 적는다). */
    private static final WeakHashMap<Context, Context> BASES = new WeakHashMap<Context, Context>();

    private Themes() {
    }

    /** 런타임이 부른다: 껍데기가 이 Context를 감쌌다. */
    public static void wrap(Context wrapper, Context base) {
        if (wrapper != base) {
            BASES.put(wrapper, base);
        }
    }

    /** 런타임이 부른다: 껍데기가 감싼 Context. 적힌 것이 없으면 null. */
    public static Context base(Context wrapper) {
        return BASES.get(wrapper);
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
            if (context instanceof ContextThemeWrapper
                    && !(context instanceof android.app.Activity)) {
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
                // 테마를 따로 갖지 않는 껍데기: 폰에서처럼 감싼 Context의 테마 그 객체다.
                return of(((ContextWrapper) context).getBaseContext());
            } else {
                theme.applyStyle(Host.manifestTheme(context), true);
            }
            THEMES.put(context, theme);
        }
        return theme;
    }

    /**
     * `Context.setTheme`: 테마를 아직 아무도 묻지 않았으면 그 스타일로 시작하고, 이미 있으면
     * 폰에서처럼 같은 테마 객체 위에 덧입힌다 (그 객체를 쥐고 있는 쪽도 새 값을 본다: 시작 화면용
     * 테마에서 진짜 테마로 넘어가는 앱이 이렇게 한다).
     */
    public static void set(Context context, int style) {
        Resources.Theme theme = THEMES.get(context);
        if (theme == null) {
            theme = context.getResources().newTheme();
            THEMES.put(context, theme);
        }
        theme.applyStyle(style, true);
    }
}
