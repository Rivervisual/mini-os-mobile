package com.android.systemui;

import android.app.Notification;
import android.net.LocalSocket;
import android.net.LocalSocketAddress;
import android.os.Bundle;
import android.service.notification.NotificationListenerService;
import android.service.notification.StatusBarNotification;
import android.util.Log;
import java.nio.charset.StandardCharsets;
import java.util.concurrent.ExecutorService;
import java.util.concurrent.Executors;

/**
 * Meneruskan notifikasi app Android ke panel Mini OS lewat `/run/xdg/notif.sock`
 * (host: `/run/dockdroid/notif.sock`), satu baris: `paket TAB judul TAB isi`.
 */
public final class NotifBridge extends NotificationListenerService {
    private static final String SOCK = "/run/xdg/notif.sock";
    private static final int MAX_TEXT = 500;

    private final ExecutorService out = Executors.newSingleThreadExecutor();

    @Override
    public void onNotificationPosted(StatusBarNotification sbn) {
        Notification n = sbn.getNotification();
        // Pemutar musik, unduhan berjalan, dan ringkasan grup bukan kejadian baru.
        if (n == null || sbn.isOngoing() || (n.flags & Notification.FLAG_GROUP_SUMMARY) != 0) {
            return;
        }
        Bundle extras = n.extras;
        String title = clean(extras.getCharSequence(Notification.EXTRA_TITLE));
        String text = clean(extras.getCharSequence(Notification.EXTRA_TEXT));
        if (title.isEmpty() && text.isEmpty()) {
            return;
        }
        String line = sbn.getPackageName() + "\t" + title + "\t" + text + "\n";
        out.execute(() -> send(line));
    }

    @Override
    public void onDestroy() {
        out.shutdown();
        super.onDestroy();
    }

    private static String clean(CharSequence s) {
        if (s == null) {
            return "";
        }
        String t = s.toString().replaceAll("[\\t\\r\\n]+", " ").trim();
        return t.length() > MAX_TEXT ? t.substring(0, MAX_TEXT) : t;
    }

    private static void send(String line) {
        try (LocalSocket sock = new LocalSocket()) {
            sock.connect(new LocalSocketAddress(SOCK, LocalSocketAddress.Namespace.FILESYSTEM));
            sock.getOutputStream().write(line.getBytes(StandardCharsets.UTF_8));
        } catch (Exception e) {
            // Shell tidak mendengarkan: notifikasi tetap ada di Android.
            Log.w("NotifBridge", "Gagal mengirim ke " + SOCK, e);
        }
    }
}
