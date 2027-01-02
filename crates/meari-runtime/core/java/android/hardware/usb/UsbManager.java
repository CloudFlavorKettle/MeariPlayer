/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.hardware.usb;

import java.util.HashMap;

/** USB로 이어진 기기를 다루는 곳. 메아리에는 이어진 기기가 없다. */
public class UsbManager {
    public static final String ACTION_USB_DEVICE_ATTACHED =
            "android.hardware.usb.action.USB_DEVICE_ATTACHED";
    public static final String ACTION_USB_DEVICE_DETACHED =
            "android.hardware.usb.action.USB_DEVICE_DETACHED";
    public static final String EXTRA_DEVICE = "device";
    public static final String EXTRA_PERMISSION_GRANTED = "permission";

    public HashMap<String, UsbDevice> getDeviceList() {
        return new HashMap<String, UsbDevice>();
    }

    public boolean hasPermission(UsbDevice device) {
        return false;
    }

    public void requestPermission(UsbDevice device, android.app.PendingIntent pi) {
        dev.meari.android.Host.notice("UsbManager.requestPermission (USB 기기 없음)");
    }

    public UsbDeviceConnection openDevice(UsbDevice device) {
        return null;
    }
}
