package com.android.systemui.keyguard;

import android.app.Service;
import android.content.Intent;
import android.os.Binder;
import android.os.IBinder;
import android.os.Parcel;

/**
 * Stub KeyguardService ringan yang langsung menjawab transaksi Binder Android 13
 * `com.android.internal.policy.IKeyguardService` (kode diverifikasi dari framework.jar):
 *   2  = addStateMonitorCallback(IKeyguardStateCallback) -> showing=false, trusted=true
 *   11 = onScreenTurningOn(IKeyguardDrawnCallback)       -> langsung panggil onDrawn()
 * Menghilangkan `Keyguard drawn timeout` (+5s) dan deadlock boot WindowManager.
 */
public final class KeyguardService extends Service {
    private static final String DESC_SERVICE = "com.android.internal.policy.IKeyguardService";
    private static final String DESC_STATE_CB = "com.android.internal.policy.IKeyguardStateCallback";
    private static final String DESC_DRAWN_CB = "com.android.internal.policy.IKeyguardDrawnCallback";

    private static final int TX_ADD_STATE_MONITOR = 2;
    private static final int TX_ON_SCREEN_TURNING_ON = 11;

    private static final int CB_ON_SHOWING = 1;
    private static final int CB_ON_SIM_SECURE = 2;
    private static final int CB_ON_INPUT_RESTRICTED = 3;
    private static final int CB_ON_TRUSTED = 4;
    private static final int CB_ON_DRAWN = 1;

    private final Binder mBinder = new KeyguardBinder();

    private static final class KeyguardBinder extends Binder {
        @Override
        protected boolean onTransact(int code, Parcel data, Parcel reply, int flags) {
            if (code == INTERFACE_TRANSACTION) {
                if (reply != null) reply.writeString(DESC_SERVICE);
                return true;
            }
            if (code == TX_ADD_STATE_MONITOR) {
                try {
                    data.enforceInterface(DESC_SERVICE);
                    IBinder cb = data.readStrongBinder();
                    if (cb != null) {
                        notifyUnlocked(cb);
                    }
                } catch (Throwable ignored) {}
                return true;
            }
            if (code == TX_ON_SCREEN_TURNING_ON) {
                try {
                    data.enforceInterface(DESC_SERVICE);
                    IBinder cb = data.readStrongBinder();
                    if (cb != null) {
                        notifyDrawn(cb);
                    }
                } catch (Throwable ignored) {}
                return true;
            }
            if (code >= 1 && code <= 24) {
                return true;
            }
            try {
                return super.onTransact(code, data, reply, flags);
            } catch (Throwable t) {
                return false;
            }
        }
    }

    private static void notifyUnlocked(IBinder cb) {
        sendBoolInt(cb, CB_ON_SHOWING, 0, 0);          // showing=false, userId=0
        sendBool(cb, CB_ON_SIM_SECURE, 0);             // simSecure=false
        sendBool(cb, CB_ON_INPUT_RESTRICTED, 0);       // inputRestricted=false
        sendBool(cb, CB_ON_TRUSTED, 1);                // trusted=true
    }

    private static void notifyDrawn(IBinder cb) {
        Parcel p = Parcel.obtain();
        try {
            p.writeInterfaceToken(DESC_DRAWN_CB);
            cb.transact(CB_ON_DRAWN, p, null, IBinder.FLAG_ONEWAY);
        } catch (Throwable ignored) {
        } finally {
            p.recycle();
        }
    }

    private static void sendBool(IBinder cb, int code, int val) {
        Parcel p = Parcel.obtain();
        try {
            p.writeInterfaceToken(DESC_STATE_CB);
            p.writeInt(val);
            cb.transact(code, p, null, IBinder.FLAG_ONEWAY);
        } catch (Throwable ignored) {
        } finally {
            p.recycle();
        }
    }

    private static void sendBoolInt(IBinder cb, int code, int bval, int ival) {
        Parcel p = Parcel.obtain();
        try {
            p.writeInterfaceToken(DESC_STATE_CB);
            p.writeInt(bval);
            p.writeInt(ival);
            cb.transact(code, p, null, IBinder.FLAG_ONEWAY);
        } catch (Throwable ignored) {
        } finally {
            p.recycle();
        }
    }

    @Override
    public IBinder onBind(Intent intent) {
        return mBinder;
    }
}
