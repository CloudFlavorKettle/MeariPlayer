/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.widget;

import android.content.Context;
import android.database.Cursor;
import android.view.LayoutInflater;
import android.view.View;
import android.view.ViewGroup;

/** 줄의 뷰를 화면 XML 하나로 만드는 커서 어댑터. */
public abstract class ResourceCursorAdapter extends CursorAdapter {
    private int layout;
    private int dropDownLayout;
    private final LayoutInflater inflater;

    public ResourceCursorAdapter(Context context, int layout, Cursor c) {
        super(context, c);
        this.layout = layout;
        dropDownLayout = layout;
        inflater = LayoutInflater.from(context);
    }

    public ResourceCursorAdapter(Context context, int layout, Cursor c, boolean autoRequery) {
        this(context, layout, c);
    }

    public ResourceCursorAdapter(Context context, int layout, Cursor c, int flags) {
        this(context, layout, c);
    }

    public View newView(Context context, Cursor cursor, ViewGroup parent) {
        return inflater.inflate(layout, parent, false);
    }

    public View newDropDownView(Context context, Cursor cursor, ViewGroup parent) {
        return inflater.inflate(dropDownLayout, parent, false);
    }

    public void setViewResource(int layout) {
        this.layout = layout;
    }

    public void setDropDownViewResource(int dropDownLayout) {
        this.dropDownLayout = dropDownLayout;
    }
}
