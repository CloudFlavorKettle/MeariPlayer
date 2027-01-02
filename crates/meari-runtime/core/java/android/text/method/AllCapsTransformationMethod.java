/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.text.method;

import android.content.Context;
import android.graphics.Rect;
import android.view.View;

public class AllCapsTransformationMethod implements TransformationMethod {
    public AllCapsTransformationMethod(Context context) {
    }

    public CharSequence getTransformation(CharSequence source, View view) {
        return source == null ? null : source.toString().toUpperCase();
    }

    public void onFocusChanged(View view, CharSequence sourceText, boolean focused, int direction,
            Rect previouslyFocusedRect) {
    }
}
