/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/** 폰의 사용자(계정)들을 다루는 곳. 메아리에는 사용자가 하나뿐이고 잠겨 있지 않다. */
public class UserManager {
    public boolean isUserUnlocked() {
        return true;
    }

    public boolean isSystemUser() {
        return true;
    }

    public boolean isUserAGoat() {
        return false;
    }

    public boolean hasUserRestriction(String restrictionKey) {
        return false;
    }

    public Bundle getUserRestrictions() {
        return new Bundle();
    }

    public Bundle getApplicationRestrictions(String packageName) {
        return new Bundle();
    }

    public int getUserCount() {
        return 1;
    }
}
