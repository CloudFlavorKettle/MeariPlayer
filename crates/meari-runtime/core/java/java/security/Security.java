/*
 * 메아리 플레이어의 자바 기본 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package java.security;

import java.util.ArrayList;
import java.util.HashMap;
import java.util.HashSet;
import java.util.Set;

/**
 * 보안 알고리즘을 내놓는 곳들의 목록. 처음에는 알고리즘이 하나도 없는 메아리의 것 하나가 있고,
 * 앱이 넣은 것을 더 담는다 (메아리는 거기서 알고리즘을 찾지 않는다).
 */
public final class Security {
    private static final ArrayList<Provider> PROVIDERS = new ArrayList<Provider>();
    private static final HashMap<String, String> PROPERTIES = new HashMap<String, String>();

    static {
        // 폰에는 언제나 하나 이상 있다 (첫째 것의 이름을 묻는 앱이 있다). 메아리의 것은 비어 있다.
        PROVIDERS.add(new Provider("Meari", 1.0, "Meari runtime (no algorithms)") {
        });
    }

    private Security() {
    }

    public static synchronized int insertProviderAt(Provider provider, int position) {
        if (getProvider(provider.getName()) != null) {
            return -1;
        }
        int at = position < 1 || position > PROVIDERS.size() ? PROVIDERS.size() : position - 1;
        PROVIDERS.add(at, provider);
        return at + 1;
    }

    public static int addProvider(Provider provider) {
        return insertProviderAt(provider, 0);
    }

    public static synchronized void removeProvider(String name) {
        Provider found = getProvider(name);
        if (found != null) {
            PROVIDERS.remove(found);
        }
    }

    public static synchronized Provider[] getProviders() {
        return PROVIDERS.toArray(new Provider[PROVIDERS.size()]);
    }

    public static Provider[] getProviders(String filter) {
        return null;
    }

    public static synchronized Provider getProvider(String name) {
        for (int i = 0; i < PROVIDERS.size(); i++) {
            if (PROVIDERS.get(i).getName().equals(name)) {
                return PROVIDERS.get(i);
            }
        }
        return null;
    }

    public static synchronized String getProperty(String key) {
        return PROPERTIES.get(key);
    }

    public static synchronized void setProperty(String key, String value) {
        PROPERTIES.put(key, value);
    }

    public static Set<String> getAlgorithms(String serviceName) {
        return new HashSet<String>();
    }
}
