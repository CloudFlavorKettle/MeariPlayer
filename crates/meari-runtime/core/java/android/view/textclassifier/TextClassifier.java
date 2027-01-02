/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.textclassifier;

/** 글에서 전화번호·주소 같은 것을 알아보는 것. 메아리에는 없다: 아무것도 알아보지 않는 것 하나만 있다. */
public interface TextClassifier {
    String TYPE_UNKNOWN = "";
    String TYPE_OTHER = "other";
    String TYPE_EMAIL = "email";
    String TYPE_PHONE = "phone";
    String TYPE_ADDRESS = "address";
    String TYPE_URL = "url";

    TextClassifier NO_OP = new TextClassifier() {
    };
}
