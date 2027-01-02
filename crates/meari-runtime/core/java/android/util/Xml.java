/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.util;

import org.kxml2.io.KXmlParser;
import org.xmlpull.v1.XmlPullParser;
import org.xmlpull.v1.XmlPullParserException;

/** XML 도구들. 글로 된 XML은 KXml(AOSP의 것)이 읽는다. XML 쓰기(newSerializer)는 없다. */
public class Xml {
    public static String FEATURE_RELAXED = "http://xmlpull.org/v1/doc/features.html#relaxed";

    private Xml() {
    }

    /** 글로 된 XML을 읽어 갈 것. 이름 공간을 가려 읽게 켜 둔다 (폰과 같다). */
    public static XmlPullParser newPullParser() {
        try {
            KXmlParser parser = new KXmlParser();
            parser.setFeature(XmlPullParser.FEATURE_PROCESS_DOCDECL, true);
            parser.setFeature(XmlPullParser.FEATURE_PROCESS_NAMESPACES, true);
            return parser;
        } catch (XmlPullParserException e) {
            throw new AssertionError();
        }
    }

    /** 읽어 가는 것을 속성 묶음으로. 앱 안의 XML 리소스를 읽는 것만 된다. */
    public static AttributeSet asAttributeSet(XmlPullParser parser) {
        if (parser instanceof AttributeSet) {
            return (AttributeSet) parser;
        }
        throw new UnsupportedOperationException(
                "메아리: 글로 된 XML의 속성 묶음은 아직 없습니다 (Xml.asAttributeSet)");
    }
}
