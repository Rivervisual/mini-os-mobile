// Fungsi GL dimuat dari driver vendor saat jalan (tidak di-link), dipakai gpu.c dan scene.c.
#include <EGL/egl.h>
#include <EGL/eglext.h>
#include <GLES3/gl3.h>
#include <GLES2/gl2ext.h>

#define GL_FUNCS(X) \
    X(glGetString) X(glGenRenderbuffers) X(glBindRenderbuffer) X(glGenFramebuffers) X(glBindFramebuffer) \
    X(glFramebufferRenderbuffer) X(glCheckFramebufferStatus) X(glGetError) X(glViewport) X(glEnable) \
    X(glDisable) X(glClear) X(glClearColor) X(glFinish) X(glFlush) \
    X(glFenceSync) X(glClientWaitSync) X(glDeleteSync) \
    X(glGenBuffers) X(glBindBuffer) X(glBufferData) X(glBufferSubData) \
    X(glEnableVertexAttribArray) X(glDisableVertexAttribArray) X(glVertexAttribPointer) \
    X(glCreateShader) X(glShaderSource) \
    X(glCompileShader) X(glCreateProgram) X(glAttachShader) X(glLinkProgram) X(glGetProgramiv) \
    X(glGetProgramInfoLog) X(glUseProgram) X(glGetUniformLocation) X(glBlendFuncSeparate) X(glPixelStorei) \
    X(glUniform2f) X(glUniform4f) X(glUniform1f) X(glUniform1i) X(glUniform3fv) X(glDrawArrays) \
    X(glScissor) X(glReadPixels) X(glBlendFunc) X(glBlitFramebuffer) X(glTexSubImage2D) X(glBindTexture) X(glGenTextures) X(glTexImage2D) X(glTexParameteri) X(glFramebufferTexture2D)

#define DECLARE(n) extern __typeof__(&n) p_##n;
GL_FUNCS(DECLARE)
