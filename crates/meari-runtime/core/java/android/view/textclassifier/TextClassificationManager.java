/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.view.textclassifier;

public final class TextClassificationManager {
    private TextClassifier classifier = TextClassifier.NO_OP;

    public TextClassifier getTextClassifier() {
        return classifier;
    }

    public void setTextClassifier(TextClassifier textClassifier) {
        classifier = textClassifier == null ? TextClassifier.NO_OP : textClassifier;
    }
}
