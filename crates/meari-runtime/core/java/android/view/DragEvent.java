/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

/** 끌어다 놓기에서 일어난 일. 메아리에는 앱 안의 끌어다 놓기가 없어 만들어지지 않는다. */
public class DragEvent {
    public static final int ACTION_DRAG_STARTED = 1;
    public static final int ACTION_DRAG_LOCATION = 2;
    public static final int ACTION_DROP = 3;
    public static final int ACTION_DRAG_ENDED = 4;
    public static final int ACTION_DRAG_ENTERED = 5;
    public static final int ACTION_DRAG_EXITED = 6;

    private DragEvent() {
    }

    public int getAction() {
        return 0;
    }

    public float getX() {
        return 0;
    }

    public float getY() {
        return 0;
    }

    public android.content.ClipData getClipData() {
        return null;
    }

    public android.content.ClipDescription getClipDescription() {
        return null;
    }

    public Object getLocalState() {
        return null;
    }

    public boolean getResult() {
        return false;
    }
}
