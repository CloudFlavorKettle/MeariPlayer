/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.hardware.usb;

/** USB로 이어진 기기 하나. 메아리에서는 만들어지지 않는다 (이름만 있다). */
public class UsbDevice {
    UsbDevice() {
    }

    public String getDeviceName() {
        return "";
    }

    public int getVendorId() {
        return 0;
    }

    public int getProductId() {
        return 0;
    }

    public int getDeviceId() {
        return 0;
    }

    public int getInterfaceCount() {
        return 0;
    }
}
