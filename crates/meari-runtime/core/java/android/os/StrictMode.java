/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.os;

/**
 * 앱이 하면 안 되는 일(메인 스레드에서 파일 읽기 등)을 잡아내는 개발용 도구. 메아리에는 이
 * 검사가 없다: 정책은 받아서 기억만 한다.
 */
public final class StrictMode {
    private static ThreadPolicy threadPolicy = ThreadPolicy.LAX;
    private static VmPolicy vmPolicy = VmPolicy.LAX;

    private StrictMode() {
    }

    public static final class ThreadPolicy {
        public static final ThreadPolicy LAX = new ThreadPolicy();

        private ThreadPolicy() {
        }

        public static final class Builder {
            public Builder() {
            }

            public Builder(ThreadPolicy policy) {
            }

            public Builder detectAll() { return this; }
            public Builder permitAll() { return this; }
            public Builder detectNetwork() { return this; }
            public Builder permitNetwork() { return this; }
            public Builder detectDiskReads() { return this; }
            public Builder permitDiskReads() { return this; }
            public Builder detectDiskWrites() { return this; }
            public Builder permitDiskWrites() { return this; }
            public Builder detectCustomSlowCalls() { return this; }
            public Builder permitCustomSlowCalls() { return this; }
            public Builder detectResourceMismatches() { return this; }
            public Builder permitResourceMismatches() { return this; }
            public Builder detectUnbufferedIo() { return this; }
            public Builder permitUnbufferedIo() { return this; }
            public Builder penaltyLog() { return this; }
            public Builder penaltyDeath() { return this; }
            public Builder penaltyDeathOnNetwork() { return this; }
            public Builder penaltyDialog() { return this; }
            public Builder penaltyDropBox() { return this; }
            public Builder penaltyFlashScreen() { return this; }

            public ThreadPolicy build() {
                return new ThreadPolicy();
            }
        }
    }

    public static final class VmPolicy {
        public static final VmPolicy LAX = new VmPolicy();

        private VmPolicy() {
        }

        public static final class Builder {
            public Builder() {
            }

            public Builder(VmPolicy base) {
            }

            public Builder detectAll() { return this; }
            public Builder detectActivityLeaks() { return this; }
            public Builder detectLeakedSqlLiteObjects() { return this; }
            public Builder detectLeakedClosableObjects() { return this; }
            public Builder detectLeakedRegistrationObjects() { return this; }
            public Builder detectFileUriExposure() { return this; }
            public Builder detectCleartextNetwork() { return this; }
            public Builder detectContentUriWithoutPermission() { return this; }
            public Builder detectUntaggedSockets() { return this; }
            public Builder detectNonSdkApiUsage() { return this; }
            public Builder setClassInstanceLimit(Class klass, int instanceLimit) { return this; }
            public Builder penaltyLog() { return this; }
            public Builder penaltyDeath() { return this; }
            public Builder penaltyDeathOnCleartextNetwork() { return this; }
            public Builder penaltyDeathOnFileUriExposure() { return this; }
            public Builder penaltyDropBox() { return this; }

            public VmPolicy build() {
                return new VmPolicy();
            }
        }
    }

    public static void setThreadPolicy(ThreadPolicy policy) {
        threadPolicy = policy;
    }

    public static ThreadPolicy getThreadPolicy() {
        return threadPolicy;
    }

    public static ThreadPolicy allowThreadDiskReads() {
        return threadPolicy;
    }

    public static ThreadPolicy allowThreadDiskWrites() {
        return threadPolicy;
    }

    public static void setVmPolicy(VmPolicy policy) {
        vmPolicy = policy;
    }

    public static VmPolicy getVmPolicy() {
        return vmPolicy;
    }

    public static void enableDefaults() {
    }

    public static void noteSlowCall(String name) {
    }
}
