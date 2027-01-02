/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.lang;

/** 클래스가 든 꾸러미. 메아리는 이름만 안다. */
public class Package {
    private final String name;

    Package(String name) {
        this.name = name;
    }

    /** 런타임이 부른다: 클래스 이름에서 꾸러미를 만든다. 꾸러미가 없는 클래스면 null. */
    static Package of(String className) {
        int dot = className.lastIndexOf('.');
        return dot < 0 ? null : new Package(className.substring(0, dot));
    }

    public String getName() {
        return name;
    }

    public String getImplementationTitle() {
        return null;
    }

    public String getImplementationVersion() {
        return null;
    }

    public String getImplementationVendor() {
        return null;
    }

    public String getSpecificationTitle() {
        return null;
    }

    public String getSpecificationVersion() {
        return null;
    }

    public String getSpecificationVendor() {
        return null;
    }

    public boolean isSealed() {
        return false;
    }

    @Override
    public int hashCode() {
        return name.hashCode();
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof Package && ((Package) other).name.equals(name);
    }

    @Override
    public String toString() {
        return "package " + name;
    }
}
