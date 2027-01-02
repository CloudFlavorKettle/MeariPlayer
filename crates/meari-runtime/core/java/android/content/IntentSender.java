/*
 * 메아리 플레이어의 안드로이드 부품. 메아리 프로젝트가 직접 쓴 파일이다 (Apache-2.0).
 * 공개된 API 설명에 맞춰 새로 썼다.
 */
package android.content;

import android.os.Bundle;
import android.os.Handler;
import android.os.Parcel;
import android.os.Parcelable;
import android.util.AndroidException;

/** 다른 앱이 대신 보내 줄 부탁. 메아리에는 다른 앱이 없어 만들어지는 일이 없다. */
public class IntentSender implements Parcelable {
    public static class SendIntentException extends AndroidException {
        public SendIntentException() {
        }

        public SendIntentException(String name) {
            super(name);
        }

        public SendIntentException(Exception cause) {
            super(cause);
        }
    }

    public interface OnFinished {
        void onSendFinished(IntentSender intentSender, Intent intent, int resultCode,
                String resultData, Bundle resultExtras);
    }

    IntentSender() {
    }

    public void sendIntent(Context context, int code, Intent intent, OnFinished onFinished,
            Handler handler) throws SendIntentException {
        throw new SendIntentException("메아리에는 다른 앱이 없습니다");
    }

    public String getCreatorPackage() {
        return null;
    }

    public int describeContents() {
        return 0;
    }

    public void writeToParcel(Parcel out, int flags) {
    }
}
