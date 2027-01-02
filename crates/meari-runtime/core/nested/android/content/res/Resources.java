/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 *
 * 바깥 클래스는 런타임이 Rust로 구현한다. 이 파일에서는 안쪽 클래스들만 core.dex에
 * 들어가고, 바깥 클래스는 컴파일을 위한 빈 껍데기다.
 */
package android.content.res;

import android.util.AttributeSet;
import android.util.TypedValue;
import dev.meari.android.Host;

public class Resources {
    /**
     * 테마: 화면에 걸리는 꾸밈 값들. 스타일 리소스 하나(매니페스트에 적힌 것)와 그 위에 덧입힌
     * 스타일들이다. 앱의 리소스에 적힌 값만 안다: 안드로이드 자체의 테마(Theme.Material 등)가
     * 정해 주는 값은 메아리에 없어서 "없다"고 답한다.
     */
    public final class Theme {
        /** 입혀진 스타일들. 나중 것이 먼저다. */
        private int[] styles = new int[0];
        private android.content.Context context;

        public Theme() {
        }

        /** 런타임이 쓴다: 이 테마가 걸린 Context. */
        public void attach(android.content.Context context) {
            this.context = context;
        }

        /** 런타임이 쓴다: 입혀진 스타일들 (고치지 말 것). */
        public int[] styles() {
            return styles;
        }

        public boolean resolveAttribute(int resid, TypedValue outValue, boolean resolveRefs) {
            return Host.themeValue(styles, resid, outValue, resolveRefs);
        }

        public void applyStyle(int resId, boolean force) {
            if (resId == 0) {
                return;
            }
            int[] next = new int[styles.length + 1];
            if (force) {
                System.arraycopy(styles, 0, next, 0, styles.length);
                next[styles.length] = resId;
            } else {
                // 이미 있는 값을 덮지 않는다: 맨 밑에 깐다.
                System.arraycopy(styles, 0, next, 1, styles.length);
                next[0] = resId;
            }
            styles = next;
        }

        public void setTo(Theme other) {
            styles = other.styles.clone();
        }

        public TypedArray obtainStyledAttributes(int[] attrs) {
            return Host.styled(context, styles, null, attrs, 0, 0);
        }

        public TypedArray obtainStyledAttributes(int resId, int[] attrs) {
            return Host.styled(context, styles, null, attrs, 0, resId);
        }

        public TypedArray obtainStyledAttributes(AttributeSet set, int[] attrs, int defStyleAttr,
                int defStyleRes) {
            return Host.styled(context, styles, set, attrs, defStyleAttr, defStyleRes);
        }

        public Resources getResources() {
            return Resources.this;
        }

        public android.graphics.drawable.Drawable getDrawable(int id) {
            return Host.drawable(context, id);
        }

        public int getChangingConfigurations() {
            return 0;
        }
    }
}
