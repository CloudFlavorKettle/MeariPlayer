/*
 * 메아리 플레이어의 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package dev.meari.android;

import android.content.res.XmlResourceParser;
import android.util.AttributeSet;
import java.io.InputStream;
import java.io.Reader;
import org.xmlpull.v1.XmlPullParserException;

/**
 * 앱 안의 XML 리소스를 읽어 가는 것 (Resources.getXml 등이 준다). 런타임이 미리 펴 둔 요소
 * 목록을 차례로 밟는다. 메아리가 읽은 XML에는 요소와 속성만 남아 있어서, 요소 사이의 글(TEXT)과
 * 주석은 나오지 않는다. 줄 번호도 모른다 (-1).
 */
public final class XmlBlock implements XmlResourceParser {
    /** 런타임이 펴 준 목록: 조각마다 (이름, 이름 공간, 속성 묶음). 끝나는 조각은 속성 묶음이 null. */
    private final Object[] nodes;
    /** 지금 서 있는 조각. -1이면 문서의 맨 앞, 조각 수와 같으면 문서의 끝. */
    private int at = -1;
    private int depth;
    /** 지금 서 있는 요소의 속성 묶음. 런타임도 이 필드를 읽는다 (이름을 바꾸지 말 것). */
    private AttributeSet current;

    private XmlBlock(Object[] nodes) {
        this.nodes = nodes;
    }

    /** 리소스 번호의 XML 파일을 연다. */
    public static XmlBlock open(int resource) {
        return new XmlBlock(Host.xmlNodes(resource));
    }

    private int count() {
        return nodes.length / 3;
    }

    private boolean onTag() {
        return at >= 0 && at < count();
    }

    public int getEventType() {
        if (at < 0) {
            return START_DOCUMENT;
        }
        if (at >= count()) {
            return END_DOCUMENT;
        }
        return nodes[at * 3 + 2] != null ? START_TAG : END_TAG;
    }

    public int next() {
        if (at >= count()) {
            return END_DOCUMENT;
        }
        // 끝나는 조각을 떠날 때 한 겹 올라온다.
        if (onTag() && getEventType() == END_TAG) {
            depth--;
        }
        at++;
        current = null;
        if (at >= count()) {
            return END_DOCUMENT;
        }
        Object attributes = nodes[at * 3 + 2];
        if (attributes != null) {
            depth++;
            current = (AttributeSet) attributes;
            return START_TAG;
        }
        return END_TAG;
    }

    public int nextToken() {
        return next();
    }

    public int nextTag() throws XmlPullParserException {
        int type = next();
        if (type != START_TAG && type != END_TAG) {
            throw new XmlPullParserException("expected start or end tag", this, null);
        }
        return type;
    }

    public String nextText() throws XmlPullParserException {
        if (getEventType() != START_TAG) {
            throw new XmlPullParserException("parser must be on START_TAG to read next text",
                    this, null);
        }
        // 글은 남아 있지 않다: 바로 끝나는 요소면 빈 글이다.
        if (next() != END_TAG) {
            throw new XmlPullParserException("parser must be on END_TAG after nextText",
                    this, null);
        }
        return "";
    }

    public void require(int type, String namespace, String name) throws XmlPullParserException {
        if (type != getEventType()
                || (namespace != null && !namespace.equals(getNamespace()))
                || (name != null && !name.equals(getName()))) {
            throw new XmlPullParserException("expected " + TYPES[type] + getPositionDescription());
        }
    }

    public String getName() {
        return onTag() ? (String) nodes[at * 3] : null;
    }

    public String getNamespace() {
        Object namespace = onTag() ? nodes[at * 3 + 1] : null;
        return namespace == null ? "" : (String) namespace;
    }

    public String getPrefix() {
        return null;
    }

    public int getDepth() {
        return depth;
    }

    public String getText() {
        return null;
    }

    public char[] getTextCharacters(int[] holderForStartAndLength) {
        return null;
    }

    public boolean isWhitespace() throws XmlPullParserException {
        throw new XmlPullParserException("not on a text event", this, null);
    }

    public boolean isEmptyElementTag() {
        return false;
    }

    public int getLineNumber() {
        return -1;
    }

    public int getColumnNumber() {
        return -1;
    }

    public String getPositionDescription() {
        return "Binary XML file, element #" + at;
    }

    public void setFeature(String name, boolean state) throws XmlPullParserException {
        if (getFeature(name) != state) {
            throw new XmlPullParserException("Unsupported feature: " + name);
        }
    }

    public boolean getFeature(String name) {
        return FEATURE_PROCESS_NAMESPACES.equals(name)
                || FEATURE_REPORT_NAMESPACE_ATTRIBUTES.equals(name);
    }

    public void setProperty(String name, Object value) throws XmlPullParserException {
        throw new XmlPullParserException("setProperty() not supported");
    }

    public Object getProperty(String name) {
        return null;
    }

    public void setInput(Reader in) throws XmlPullParserException {
        throw new XmlPullParserException("setInput() not supported");
    }

    public void setInput(InputStream inputStream, String inputEncoding)
            throws XmlPullParserException {
        throw new XmlPullParserException("setInput() not supported");
    }

    public String getInputEncoding() {
        return null;
    }

    public void defineEntityReplacementText(String entityName, String replacementText)
            throws XmlPullParserException {
        throw new XmlPullParserException("defineEntityReplacementText() not supported");
    }

    public int getNamespaceCount(int depth) {
        return 0;
    }

    public String getNamespacePrefix(int pos) throws XmlPullParserException {
        throw new XmlPullParserException("getNamespacePrefix() not supported");
    }

    public String getNamespaceUri(int pos) throws XmlPullParserException {
        throw new XmlPullParserException("getNamespaceUri() not supported");
    }

    public String getNamespace(String prefix) {
        return null;
    }

    public void close() {
        at = count();
        current = null;
    }

    // 아래는 서 있는 요소의 속성들이다. 요소 위에 서 있지 않으면 속성이 없는 것으로 답한다.

    public int getAttributeCount() {
        return current == null ? -1 : current.getAttributeCount();
    }

    public String getAttributeName(int index) {
        return current == null ? null : current.getAttributeName(index);
    }

    public String getAttributeNamespace(int index) {
        return current == null ? null : Host.attrNamespace(current, index);
    }

    public String getAttributePrefix(int index) {
        return null;
    }

    public String getAttributeType(int index) {
        return "CDATA";
    }

    public boolean isAttributeDefault(int index) {
        return false;
    }

    public String getAttributeValue(int index) {
        return current == null ? null : current.getAttributeValue(index);
    }

    public String getAttributeValue(String namespace, String name) {
        return current == null ? null : current.getAttributeValue(namespace, name);
    }

    public int getAttributeNameResource(int index) {
        return current == null ? 0 : current.getAttributeNameResource(index);
    }

    public int getAttributeListValue(String namespace, String attribute, String[] options,
            int defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeListValue(namespace, attribute, options, defaultValue);
    }

    public boolean getAttributeBooleanValue(String namespace, String attribute,
            boolean defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeBooleanValue(namespace, attribute, defaultValue);
    }

    public int getAttributeResourceValue(String namespace, String attribute, int defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeResourceValue(namespace, attribute, defaultValue);
    }

    public int getAttributeIntValue(String namespace, String attribute, int defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeIntValue(namespace, attribute, defaultValue);
    }

    public int getAttributeUnsignedIntValue(String namespace, String attribute,
            int defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeUnsignedIntValue(namespace, attribute, defaultValue);
    }

    public float getAttributeFloatValue(String namespace, String attribute, float defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeFloatValue(namespace, attribute, defaultValue);
    }

    public int getAttributeListValue(int index, String[] options, int defaultValue) {
        String value = getAttributeValue(index);
        if (value != null && options != null) {
            for (int i = 0; i < options.length; i++) {
                if (value.equals(options[i])) {
                    return i;
                }
            }
        }
        return defaultValue;
    }

    public boolean getAttributeBooleanValue(int index, boolean defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeBooleanValue(index, defaultValue);
    }

    public int getAttributeResourceValue(int index, int defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeResourceValue(index, defaultValue);
    }

    public int getAttributeIntValue(int index, int defaultValue) {
        return current == null ? defaultValue : current.getAttributeIntValue(index, defaultValue);
    }

    public int getAttributeUnsignedIntValue(int index, int defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeUnsignedIntValue(index, defaultValue);
    }

    public float getAttributeFloatValue(int index, float defaultValue) {
        return current == null ? defaultValue
                : current.getAttributeFloatValue(index, defaultValue);
    }

    public String getIdAttribute() {
        return current == null ? null : current.getIdAttribute();
    }

    public String getClassAttribute() {
        return current == null ? null : current.getClassAttribute();
    }

    public int getIdAttributeResourceValue(int defaultValue) {
        return current == null ? defaultValue : current.getIdAttributeResourceValue(defaultValue);
    }

    public int getStyleAttribute() {
        return current == null ? 0 : current.getStyleAttribute();
    }
}
