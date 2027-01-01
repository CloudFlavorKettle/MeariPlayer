/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view;

import android.graphics.drawable.Drawable;

/** 메뉴 항목 아래에 딸린 메뉴. */
public interface SubMenu extends Menu {
    SubMenu setHeaderTitle(int titleRes);

    SubMenu setHeaderTitle(CharSequence title);

    SubMenu setHeaderIcon(int iconRes);

    SubMenu setHeaderIcon(Drawable icon);

    SubMenu setHeaderView(View view);

    void clearHeader();

    SubMenu setIcon(int iconRes);

    SubMenu setIcon(Drawable icon);

    MenuItem getItem();
}
