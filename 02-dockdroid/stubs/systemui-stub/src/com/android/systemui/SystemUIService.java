package com.android.systemui;

import android.app.Service;
import android.content.Intent;
import android.os.IBinder;

public final class SystemUIService extends Service {
    @Override
    public IBinder onBind(Intent intent) {
        return null;
    }
}
