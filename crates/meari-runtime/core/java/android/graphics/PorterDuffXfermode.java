/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.graphics;

/**
 * 섞는 방식 하나를 Paint에 다는 것. 도형을 그릴 때 따른다 (그림과 글자를 그릴 때는 아니다).
 * OVERLAY만 없다 (덧칠이 된다).
 */
public class PorterDuffXfermode extends Xfermode {
    final PorterDuff.Mode mode;

    public PorterDuffXfermode(PorterDuff.Mode mode) {
        this.mode = mode;
    }
}
