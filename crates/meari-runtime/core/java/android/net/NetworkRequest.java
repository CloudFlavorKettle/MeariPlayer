/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.net;

/** 어떤 연결을 바라는지. 받기만 한다. */
public class NetworkRequest {
    NetworkRequest() {
    }

    public static class Builder {
        public Builder() {
        }

        public Builder addCapability(int capability) { return this; }
        public Builder removeCapability(int capability) { return this; }
        public Builder addTransportType(int transportType) { return this; }
        public Builder removeTransportType(int transportType) { return this; }

        public NetworkRequest build() {
            return new NetworkRequest();
        }
    }
}
