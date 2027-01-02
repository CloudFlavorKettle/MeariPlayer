/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net;

/** 연결 하나. 메아리에는 연결이 없어 만들어지는 일이 없다. */
public class Network {
    Network() {
    }

    public long getNetworkHandle() {
        return 0;
    }
}
