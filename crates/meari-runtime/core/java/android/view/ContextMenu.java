/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.drawable.Drawable;

/** 뷰를 길게 눌렀을 때 뜨는 메뉴. */
public interface ContextMenu extends Menu {
    interface ContextMenuInfo {
    }

    ContextMenu setHeaderTitle(int titleRes);

    ContextMenu setHeaderTitle(CharSequence title);

    ContextMenu setHeaderIcon(int iconRes);

    ContextMenu setHeaderIcon(Drawable icon);

    ContextMenu setHeaderView(View view);

    void clearHeader();
}
