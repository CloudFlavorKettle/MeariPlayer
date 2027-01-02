/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package javax.xml.parsers;

/** XML을 문서(마디들의 나무)로 읽는 것을 만드는 곳. 설정은 기억만 한다. */
public abstract class DocumentBuilderFactory {
    private boolean namespaceAware;
    private boolean ignoringComments;
    private boolean ignoringWhitespace;
    private boolean coalescing;

    protected DocumentBuilderFactory() {
    }

    public static DocumentBuilderFactory newInstance() {
        return new dev.meari.xml.DomFactory();
    }

    public abstract DocumentBuilder newDocumentBuilder() throws ParserConfigurationException;

    public void setNamespaceAware(boolean awareness) {
        namespaceAware = awareness;
    }

    public boolean isNamespaceAware() {
        return namespaceAware;
    }

    public void setValidating(boolean validating) {
    }

    public boolean isValidating() {
        return false;
    }

    public void setIgnoringComments(boolean ignore) {
        ignoringComments = ignore;
    }

    public boolean isIgnoringComments() {
        return ignoringComments;
    }

    public void setIgnoringElementContentWhitespace(boolean whitespace) {
        ignoringWhitespace = whitespace;
    }

    public boolean isIgnoringElementContentWhitespace() {
        return ignoringWhitespace;
    }

    public void setCoalescing(boolean coalescing) {
        this.coalescing = coalescing;
    }

    public boolean isCoalescing() {
        return coalescing;
    }

    public void setExpandEntityReferences(boolean expand) {
    }

    public void setFeature(String name, boolean value) throws ParserConfigurationException {
    }

    public boolean getFeature(String name) throws ParserConfigurationException {
        return false;
    }

    public void setAttribute(String name, Object value) {
    }

    public void setXIncludeAware(boolean state) {
    }
}
