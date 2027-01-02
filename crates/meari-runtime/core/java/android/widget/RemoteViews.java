/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.app.PendingIntent;
import dev.meari.android.Host;

/**
 * 다른 곳(알림, 홈 화면 위젯)에 보여 줄 화면을 적어 둔 것. 메아리는 알림에 제목과 글만
 * 보여 주므로 적은 것을 쓰지 않는다: 받기만 한다.
 */
public class RemoteViews {
    private final String packageName;
    private final int layoutId;

    public RemoteViews(String packageName, int layoutId) {
        this.packageName = packageName;
        this.layoutId = layoutId;
        Host.notice("RemoteViews (알림에는 제목과 글만 보임)");
    }

    public String getPackage() {
        return packageName;
    }

    public int getLayoutId() {
        return layoutId;
    }

    public void setTextViewText(int viewId, CharSequence text) {
    }

    public void setTextColor(int viewId, int color) {
    }

    public void setTextViewTextSize(int viewId, int units, float size) {
    }

    public void setViewVisibility(int viewId, int visibility) {
    }

    public void setImageViewResource(int viewId, int srcId) {
    }

    public void setImageViewBitmap(int viewId, android.graphics.Bitmap bitmap) {
    }

    public void setProgressBar(int viewId, int max, int progress, boolean indeterminate) {
    }

    public void setOnClickPendingIntent(int viewId, PendingIntent pendingIntent) {
    }

    public void setInt(int viewId, String methodName, int value) {
    }

    public void setBoolean(int viewId, String methodName, boolean value) {
    }

    public void setString(int viewId, String methodName, String value) {
    }

    public void setCharSequence(int viewId, String methodName, CharSequence value) {
    }

    public void setChronometer(int viewId, long base, String format, boolean started) {
    }
}
