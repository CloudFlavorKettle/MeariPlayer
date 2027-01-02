/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.content.Context;
import android.content.ContextWrapper;
import android.content.res.Configuration;
import android.content.res.Resources;
import dev.meari.android.Themes;

/**
 * 다른 테마를 입힌 Context: 감싼 Context의 테마 위에 스타일 하나를 덧입힌다. 이 Context로
 * 테마 값을 물으면(obtainStyledAttributes 등) 덧입힌 값이 나온다. 메아리의 기본 뷰들은 테마
 * 값을 보지 않으므로 보이는 모양은 달라지지 않는다.
 */
public class ContextThemeWrapper extends ContextWrapper {
    private int themeResource;

    public ContextThemeWrapper() {
        super(null);
    }

    public ContextThemeWrapper(Context base, int themeResId) {
        super(base);
        themeResource = themeResId;
    }

    public ContextThemeWrapper(Context base, Resources.Theme theme) {
        super(base);
        if (theme != null) {
            Themes.of(this).setTo(theme);
        }
    }

    @Override
    public void setTheme(int resid) {
        themeResource = resid;
        Themes.set(this, resid);
    }

    public int getThemeResId() {
        return themeResource;
    }

    public void applyOverrideConfiguration(Configuration overrideConfiguration) {
    }

    protected void onApplyThemeResource(Resources.Theme theme, int resId, boolean first) {
    }
}
