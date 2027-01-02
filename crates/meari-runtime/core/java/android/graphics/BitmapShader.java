/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/** 그림으로 칠하기. 메아리는 아직 그리지 못한다: 이것을 건 Paint는 자기 색으로 칠한다. */
public class BitmapShader extends Shader {
    public BitmapShader(Bitmap bitmap, TileMode tileX, TileMode tileY) {
        dev.meari.android.Host.notice("BitmapShader (그림으로 칠하기)");
    }
}
