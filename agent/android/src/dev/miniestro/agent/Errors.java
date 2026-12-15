package dev.miniestro.agent;

import java.lang.reflect.InvocationTargetException;

final class Errors {
    private Errors() {}

    /** Reflection wraps the real error; logs and replies should show that one. */
    static Throwable cause(Throwable t) {
        while (t instanceof InvocationTargetException && t.getCause() != null) t = t.getCause();
        return t;
    }
}
