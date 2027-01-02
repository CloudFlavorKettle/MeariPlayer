/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.companion;

import java.util.ArrayList;
import java.util.List;

/** 폰과 짝을 이룬 기기(시계 등)를 다루는 곳. 메아리에는 그런 기기가 없다. */
public final class CompanionDeviceManager {
    public static final String EXTRA_DEVICE = "android.companion.extra.DEVICE";

    public List<String> getAssociations() {
        return new ArrayList<String>();
    }

    public void disassociate(String deviceMacAddress) {
    }
}
