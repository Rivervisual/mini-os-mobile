package com.android.systemui.wallpapers;

import android.graphics.Canvas;
import android.graphics.Color;
import android.service.wallpaper.WallpaperService;
import android.view.SurfaceHolder;

/**
 * WallpaperService stub ultra-ringan agar WindowManagerService tidak menunggu
 * `haveWallpaper` sampai 30 detik BOOT TIMEOUT saat SystemUI stub aktif.
 */
public final class ImageWallpaper extends WallpaperService {
    @Override
    public Engine onCreateEngine() {
        return new StubEngine(this);
    }

    private static final class StubEngine extends Engine {
        StubEngine(WallpaperService svc) {
            svc.super();
        }

        @Override
        public void onSurfaceCreated(SurfaceHolder holder) {
            super.onSurfaceCreated(holder);
            drawBlack(holder);
        }

        @Override
        public void onSurfaceChanged(SurfaceHolder holder, int format, int width, int height) {
            super.onSurfaceChanged(holder, format, width, height);
            drawBlack(holder);
        }

        private static void drawBlack(SurfaceHolder holder) {
            Canvas c = null;
            try {
                c = holder.lockCanvas();
                if (c != null) {
                    c.drawColor(Color.BLACK);
                }
            } catch (Throwable ignored) {
            } finally {
                if (c != null) {
                    try { holder.unlockCanvasAndPost(c); } catch (Throwable ignored) {}
                }
            }
        }
    }
}
