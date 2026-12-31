package com.android.inputmethod.latin;

import android.inputmethodservice.InputMethodService;
import android.net.LocalSocket;
import android.net.LocalSocketAddress;
import android.view.View;
import android.view.inputmethod.EditorInfo;
import java.io.OutputStream;
import java.nio.charset.StandardCharsets;

/**
 * Stub IME ultra-ringan (~13 KB) pengganti LatinIME (~99-123 MB RSS).
 * Memakai nama kelas `.LatinIME` agar langsung cocok dengan setting IME bawaan ROM.
 * Hanya mengirim "show" / "hide" ke `/run/xdg/ime.sock` (host `/run/dockdroid/ime.sock`);
 * input teks asli dikirim oleh keyboard Rust Mini OS lewat `wl_keyboard`.
 */
public final class LatinIME extends InputMethodService {
    private static final String IME_SOCK = "/run/xdg/ime.sock";

    @Override
    public View onCreateInputView() {
        View v = new View(this);
        v.setVisibility(View.GONE);
        return v;
    }

    @Override
    public void onStartInputView(EditorInfo info, boolean restarting) {
        super.onStartInputView(info, restarting);
        sendState("show\n");
    }

    @Override
    public void onFinishInputView(boolean finishingInput) {
        sendState("hide\n");
        super.onFinishInputView(finishingInput);
    }

    @Override
    public boolean onEvaluateFullscreenMode() {
        return false;
    }

    private static void sendState(final String msg) {
        new Thread(() -> {
            LocalSocket sock = new LocalSocket();
            try {
                sock.connect(new LocalSocketAddress(IME_SOCK, LocalSocketAddress.Namespace.FILESYSTEM));
                OutputStream os = sock.getOutputStream();
                os.write(msg.getBytes(StandardCharsets.US_ASCII));
                os.flush();
            } catch (Throwable ignored) {
                // Host belum siap / tidak menjalankan bridge.
            } finally {
                try { sock.close(); } catch (Throwable ignored) {}
            }
        }, "ime-stub-ipc").start();
    }
}
