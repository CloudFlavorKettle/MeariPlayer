/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

/** 앱의 부품 하나(화면 등)를 가리키는 이름: 패키지와 클래스. */
public final class ComponentName implements Comparable<ComponentName> {
    private final String packageName;
    private final String className;

    public ComponentName(String pkg, String cls) {
        if (pkg == null) {
            throw new NullPointerException("package name is null");
        }
        if (cls == null) {
            throw new NullPointerException("class name is null");
        }
        packageName = pkg;
        className = cls;
    }

    public ComponentName(Context pkg, String cls) {
        this(pkg.getPackageName(), cls);
    }

    public ComponentName(Context pkg, Class<?> cls) {
        this(pkg.getPackageName(), cls.getName());
    }

    /** 런타임이 부른다. */
    public static ComponentName of(String pkg, String cls) {
        return new ComponentName(pkg, cls);
    }

    public String getPackageName() {
        return packageName;
    }

    public String getClassName() {
        return className;
    }

    public String getShortClassName() {
        if (className.startsWith(packageName) && className.length() > packageName.length()
                && className.charAt(packageName.length()) == '.') {
            return className.substring(packageName.length());
        }
        return className;
    }

    public String flattenToString() {
        return packageName + "/" + className;
    }

    public String flattenToShortString() {
        return packageName + "/" + getShortClassName();
    }

    public static ComponentName unflattenFromString(String text) {
        int slash = text.indexOf('/');
        if (slash < 0 || slash + 1 >= text.length()) {
            return null;
        }
        String pkg = text.substring(0, slash);
        String cls = text.substring(slash + 1);
        if (cls.charAt(0) == '.') {
            cls = pkg + cls;
        }
        return new ComponentName(pkg, cls);
    }

    public String toShortString() {
        return "{" + flattenToShortString() + "}";
    }

    @Override
    public String toString() {
        return "ComponentInfo{" + flattenToShortString() + "}";
    }

    @Override
    public boolean equals(Object other) {
        return other instanceof ComponentName
                && packageName.equals(((ComponentName) other).packageName)
                && className.equals(((ComponentName) other).className);
    }

    @Override
    public int hashCode() {
        return packageName.hashCode() + className.hashCode();
    }

    public int compareTo(ComponentName that) {
        int order = packageName.compareTo(that.packageName);
        return order != 0 ? order : className.compareTo(that.className);
    }
}
