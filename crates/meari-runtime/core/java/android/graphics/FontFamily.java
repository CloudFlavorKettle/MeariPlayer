/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

import android.content.res.AssetManager;
import android.graphics.fonts.FontVariationAxis;
import java.nio.ByteBuffer;

/**
 * 글꼴 파일들의 묶음 (폰에서는 숨겨진 클래스인데, 앱의 부품이 이름으로 찾아 쓴다). 메아리는 앱이
 * 가져온 글꼴을 쓰지 않는다: 글꼴을 더하라는 말에 "못 했다"고 답해, 부르는 쪽이 기본 글꼴로
 * 돌아가게 한다.
 */
public class FontFamily {
    public FontFamily() {
    }

    public boolean addFontWeightStyle(String path, int weight, boolean style) {
        return false;
    }

    public boolean addFontWeightStyle(ByteBuffer font, int ttcIndex, java.util.List axes,
            int weight, boolean style) {
        return false;
    }

    public boolean addFont(String path) {
        return false;
    }

    public boolean addFontFromAssetManager(AssetManager mgr, String path, int cookie,
            boolean isAsset, int ttcIndex, int weight, int isItalic, FontVariationAxis[] axes) {
        return false;
    }

    public boolean addFontFromBuffer(ByteBuffer font, int ttcIndex, FontVariationAxis[] axes,
            int weight, int italic) {
        return false;
    }

    public boolean freeze() {
        return true;
    }

    public void abortCreation() {
    }
}
