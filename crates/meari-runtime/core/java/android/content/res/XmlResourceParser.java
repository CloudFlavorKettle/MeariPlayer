/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content.res;

import android.util.AttributeSet;
import org.xmlpull.v1.XmlPullParser;

/** 앱 안의 XML 리소스를 읽어 가는 것. 서 있는 요소의 속성 묶음 노릇도 한다. */
public interface XmlResourceParser extends XmlPullParser, AttributeSet, AutoCloseable {
    void close();
}
