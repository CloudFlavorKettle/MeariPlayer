/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.provider;

import android.net.Uri;

/**
 * 기기에 든 사진·소리·영상의 목록. 메아리에는 그런 목록이 없어서 폰에서 쓰는 이름(주소)만
 * 있다. 이 주소로 사진을 골라 달라고 해도 아직 고를 수 없다.
 */
public final class MediaStore {
    private MediaStore() {
    }

    public static final class Images {
        private Images() {
        }

        public static final class Media {
            private Media() {
            }

            public static final Uri INTERNAL_CONTENT_URI =
                    Uri.parse("content://media/internal/images/media");
            public static final Uri EXTERNAL_CONTENT_URI =
                    Uri.parse("content://media/external/images/media");
        }
    }
}
