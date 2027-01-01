/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.hardware;

import dev.meari.android.Host;

/**
 * 센서를 찾고 값을 받는 창구. 메아리가 도는 컴퓨터에는 기울기·나침반 같은 센서가 없으므로
 * 센서를 찾으면 없다고(null) 대답한다. 값을 계산하는 함수들은 폰에서와 같게 동작한다.
 */
public class SensorManager {
    public static final int SENSOR_DELAY_FASTEST = 0;
    public static final int SENSOR_DELAY_GAME = 1;
    public static final int SENSOR_DELAY_UI = 2;
    public static final int SENSOR_DELAY_NORMAL = 3;
    public static final float GRAVITY_EARTH = 9.80665f;
    public static final float STANDARD_GRAVITY = 9.80665f;

    public SensorManager() {
    }

    public Sensor getDefaultSensor(int type) {
        Host.notice("SensorManager.getDefaultSensor (이 컴퓨터에는 센서가 없음)");
        return null;
    }

    public boolean registerListener(SensorEventListener listener, Sensor sensor, int rate) {
        return false;
    }

    public void unregisterListener(SensorEventListener listener) {
    }

    public void unregisterListener(SensorEventListener listener, Sensor sensor) {
    }

    /**
     * 중력과 지자기 값에서 기기의 방향을 나타내는 회전 행렬을 구한다. R과 I는 길이 9(3×3)
     * 또는 16(4×4)이고 null이어도 된다. 기기가 자유 낙하 중이거나 자기장이 중력과 나란해서
     * 방향을 정할 수 없으면 false.
     */
    public static boolean getRotationMatrix(float[] R, float[] I, float[] gravity,
            float[] geomagnetic) {
        float ax = gravity[0];
        float ay = gravity[1];
        float az = gravity[2];
        float ex = geomagnetic[0];
        float ey = geomagnetic[1];
        float ez = geomagnetic[2];
        // 동쪽 = 자기장 × 중력, 북쪽 = 중력 × 동쪽.
        float hx = ey * az - ez * ay;
        float hy = ez * ax - ex * az;
        float hz = ex * ay - ey * ax;
        float h = (float) Math.sqrt(hx * hx + hy * hy + hz * hz);
        float a = (float) Math.sqrt(ax * ax + ay * ay + az * az);
        if (h < 0.1f || a == 0) {
            return false;
        }
        hx /= h;
        hy /= h;
        hz /= h;
        ax /= a;
        ay /= a;
        az /= a;
        float mx = ay * hz - az * hy;
        float my = az * hx - ax * hz;
        float mz = ax * hy - ay * hx;
        if (R != null) {
            if (R.length == 9) {
                R[0] = hx; R[1] = hy; R[2] = hz;
                R[3] = mx; R[4] = my; R[5] = mz;
                R[6] = ax; R[7] = ay; R[8] = az;
            } else if (R.length == 16) {
                R[0] = hx; R[1] = hy; R[2] = hz; R[3] = 0;
                R[4] = mx; R[5] = my; R[6] = mz; R[7] = 0;
                R[8] = ax; R[9] = ay; R[10] = az; R[11] = 0;
                R[12] = 0; R[13] = 0; R[14] = 0; R[15] = 1;
            }
        }
        if (I != null) {
            // 자기장이 수평면과 이루는 각(복각)만큼 x축으로 돌리는 행렬.
            float e = (float) Math.sqrt(ex * ex + ey * ey + ez * ez);
            if (e == 0) {
                return false;
            }
            float c = (ex * mx + ey * my + ez * mz) / e;
            float s = (ex * ax + ey * ay + ez * az) / e;
            if (I.length == 9) {
                I[0] = 1; I[1] = 0; I[2] = 0;
                I[3] = 0; I[4] = c; I[5] = s;
                I[6] = 0; I[7] = -s; I[8] = c;
            } else if (I.length == 16) {
                I[0] = 1; I[1] = 0; I[2] = 0; I[3] = 0;
                I[4] = 0; I[5] = c; I[6] = s; I[7] = 0;
                I[8] = 0; I[9] = -s; I[10] = c; I[11] = 0;
                I[12] = 0; I[13] = 0; I[14] = 0; I[15] = 1;
            }
        }
        return true;
    }

    /** 회전 행렬에서 방위각, 앞뒤 기울기, 좌우 기울기(라디안)를 구해 values에 담는다. */
    public static float[] getOrientation(float[] R, float[] values) {
        if (R.length == 9) {
            values[0] = (float) Math.atan2(R[1], R[4]);
            values[1] = (float) Math.asin(-R[7]);
            values[2] = (float) Math.atan2(-R[6], R[8]);
        } else {
            values[0] = (float) Math.atan2(R[1], R[5]);
            values[1] = (float) Math.asin(-R[9]);
            values[2] = (float) Math.atan2(-R[8], R[10]);
        }
        return values;
    }
}
