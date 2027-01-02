/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 *
 * 바깥 클래스는 런타임이 Rust로 구현한다. 이 파일에서는 안쪽 클래스들만 core.dex에
 * 들어가고, 바깥 클래스는 컴파일을 위한 빈 껍데기다.
 */
package android.widget;

public class TextView extends android.view.View {
    /** 글을 어떤 모양으로 담아 둘지. 메아리는 가리지 않는다 (준 글을 그대로 쥔다). */
    public enum BufferType {
        NORMAL, SPANNABLE, EDITABLE
    }
}
