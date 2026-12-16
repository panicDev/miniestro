package dev.miniestro.agent;

import java.io.ByteArrayOutputStream;
import java.io.InputStream;
import java.nio.charset.StandardCharsets;
import java.util.List;

/**
 * Runs a program as the shell user, the agent's own uid, without a round trip through adb.
 * argv is passed as is: no shell parses it, so values from a flow cannot add commands.
 */
final class Shell {
    private Shell() {}

    /**
     * The most a command may buffer: its output goes back as one JSON string, which must stay well
     * under the 64 MiB frame the host accepts, and a phone has less memory than the host.
     *
     * shortcut: a command that legitimately prints more than this fails; raise it when a flow needs it.
     */
    private static final int CAP = 8 << 20;

    /**
     * How long a command may run. The host stops waiting for a silent shell at 60 s, and this agent
     * answers one connection at a time, so a command that outlives the host's patience would wedge
     * the agent for good: nothing accepts the next connection while it runs.
     */
    private static final long DEADLINE_MS = 60_000;

    static void run(List<Object> argv, Codec.Emit o) throws Exception {
        String[] a = new String[argv.size()];
        for (int i = 0; i < a.length; i++) a[i] = String.valueOf(argv.get(i));
        Process p = new ProcessBuilder(a).redirectErrorStream(true).start();
        p.getOutputStream().close();
        ByteArrayOutputStream buf = new ByteArrayOutputStream(1 << 16);
        // Read on its own thread: a read of a silent pipe blocks, so the deadline could not be
        // checked between reads.
        String[] failed = new String[1];
        Thread reader = new Thread(() -> {
            InputStream in = p.getInputStream();
            byte[] chunk = new byte[1 << 16];
            try {
                int n;
                while ((n = in.read(chunk)) > 0) {
                    if (buf.size() + n > CAP) {
                        failed[0] = "the command wrote more than " + CAP + " bytes of output";
                        p.destroyForcibly();
                        return;
                    }
                    buf.write(chunk, 0, n);
                }
            } catch (Exception ended) {
                // the process was killed under it: the deadline reports that
            }
        }, "miniestro-shell");
        reader.setDaemon(true);
        reader.start();
        reader.join(DEADLINE_MS);
        if (reader.isAlive()) {
            p.destroyForcibly();
            throw new IllegalStateException(
                    "the command was still running after " + DEADLINE_MS / 1000 + " s");
        }
        if (failed[0] != null) throw new IllegalStateException(failed[0]);
        int code = p.waitFor();
        o.put("code", code).put("out", buf.toString(StandardCharsets.UTF_8.name()));
    }
}
