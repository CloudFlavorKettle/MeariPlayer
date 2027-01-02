/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security;

import java.util.Properties;

/**
 * 보안 알고리즘을 내놓는 곳. 메아리의 것에는 알고리즘이 하나도 없다. 앱이 자기 것을 만들 수는
 * 있지만 메아리는 거기서 알고리즘을 찾지 않는다.
 */
public abstract class Provider extends Properties {
    private static final long serialVersionUID = -4298000515446427739L;
    private final String name;
    private final double version;
    private final String info;

    protected Provider(String name, double version, String info) {
        this.name = name;
        this.version = version;
        this.info = info;
    }

    public String getName() {
        return name;
    }

    public double getVersion() {
        return version;
    }

    public String getInfo() {
        return info;
    }

    @Override
    public String toString() {
        return name + " version " + version;
    }

    /** 이 곳이 내놓는 알고리즘 하나. 메아리는 담아 두기만 한다. */
    public static class Service {
        private final Provider provider;
        private final String type;
        private final String algorithm;
        private final String className;

        public Service(Provider provider, String type, String algorithm, String className,
                java.util.List<String> aliases, java.util.Map<String, String> attributes) {
            this.provider = provider;
            this.type = type;
            this.algorithm = algorithm;
            this.className = className;
        }

        public final String getType() {
            return type;
        }

        public final String getAlgorithm() {
            return algorithm;
        }

        public final Provider getProvider() {
            return provider;
        }

        public final String getClassName() {
            return className;
        }

        public final String getAttribute(String name) {
            return null;
        }

        public Object newInstance(Object constructorParameter) throws NoSuchAlgorithmException {
            throw new NoSuchAlgorithmException(type + " " + algorithm + " (메아리에 없음)");
        }

        public boolean supportsParameter(Object parameter) {
            return true;
        }
    }

    public synchronized Service getService(String type, String algorithm) {
        return null;
    }

    public synchronized java.util.Set<Service> getServices() {
        return new java.util.HashSet<Service>();
    }
}
