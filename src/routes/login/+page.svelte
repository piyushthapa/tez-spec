<script lang="ts">
    import { goto } from "$app/navigation";

    let brokerId = $state("");
    let username = $state("");
    let password = $state("");
    let captcha = $state("");

    const brokers = [
        { id: "1", name: "Kumari Securities Pvt. Ltd. (Broker No. 1)" },
        {
            id: "4",
            name: "Opal Securities Investment Pvt. Ltd. (Broker No. 4)",
        },
        {
            id: "5",
            name: "Market Securities Exchange Co. Pvt. Ltd. (Broker 5)",
        },
        { id: "58", name: "Naasa Securities Co. Ltd. (Broker No. 58)" },
    ];

    function handleLogin(e: Event) {
        e.preventDefault();
        console.log("Simulating login:", { brokerId, username });
        goto("/dashboard");
    }
</script>

<div class="login-container">
    <div class="login-panel panel">
        <div
            class="panel-title"
            style="justify-content: center; padding: 16px;"
        >
            <div style="text-align: center;">
                <h2
                    style="font-size: 16px; margin: 0; color: var(--text-primary); letter-spacing: 2px;"
                >
                    TEZ AUTHENTICATION
                </h2>
                <span
                    class="text-amber"
                    style="font-size: 10px; letter-spacing: 1px;"
                    >SECURE TERMINAL ACCESS</span
                >
            </div>
        </div>

        <form onsubmit={handleLogin} class="login-form">
            <div class="form-group">
                <label for="broker"
                    >Select Broker <span class="text-amber">*</span></label
                >
                <select
                    id="broker"
                    bind:value={brokerId}
                    required
                    class="modern-select mono w-full"
                >
                    <option value="" disabled selected
                        >-- Select Member --</option
                    >
                    {#each brokers as broker}
                        <option value={broker.id}>{broker.name}</option>
                    {/each}
                </select>
            </div>

            <div class="form-group">
                <label for="username"
                    >Client Code / Username <span class="text-amber">*</span
                    ></label
                >
                <input
                    type="text"
                    id="username"
                    bind:value={username}
                    required
                    placeholder="Enter Username"
                    class="modern-input mono w-full"
                />
            </div>

            <div class="form-group">
                <label for="password"
                    >Password <span class="text-amber">*</span></label
                >
                <input
                    type="password"
                    id="password"
                    bind:value={password}
                    required
                    placeholder="Enter Password"
                    class="modern-input mono w-full"
                />
            </div>

            <div class="form-group captcha-group">
                <label for="captcha"
                    >Captcha <span class="text-amber">*</span></label
                >
                <div class="captcha-row">
                    <input
                        type="text"
                        id="captcha"
                        bind:value={captcha}
                        required
                        placeholder="Enter CAPTCHA"
                        class="modern-input mono"
                        style="flex: 1;"
                    />
                    <div class="captcha-image mock-captcha mono text-amber">
                        R 4 Q 9 Z
                    </div>
                    <button
                        type="button"
                        class="btn-refresh"
                        title="Refresh Captcha">↻</button
                    >
                </div>
            </div>

            <div class="form-actions mt-2">
                <button
                    type="submit"
                    class="btn-modern primary w-full"
                    style="padding: 12px; font-size: 14px;">SECURE LOGIN</button
                >
            </div>
        </form>

        <div
            class="footer text-muted mono text-center mt-2"
            style="font-size: 9px; padding-bottom: 16px;"
        >
            TEZ TERMINAL v0.1.0 • END-TO-END ENCRYPTED
        </div>
    </div>
</div>

<style>
    .login-container {
        display: flex;
        justify-content: center;
        align-items: center;
        min-height: calc(100vh - 40px); /* Account for global header */
        padding: var(--gap-lg);
        background-color: var(--bg-app);
        background-image: radial-gradient(
            circle at center,
            rgba(247, 166, 0, 0.03) 0%,
            transparent 50%
        );
    }

    .login-panel {
        width: 100%;
        max-width: 420px;
        border: 1px solid var(--border-focus);
        box-shadow:
            0 10px 30px rgba(0, 0, 0, 0.8),
            0 0 0 1px rgba(255, 255, 255, 0.05) inset;
    }

    .login-form {
        display: flex;
        flex-direction: column;
        gap: 16px;
        padding: 24px;
    }

    .form-group {
        display: flex;
        flex-direction: column;
        gap: 6px;
    }

    label {
        font-size: 10px;
        text-transform: uppercase;
        color: var(--text-secondary);
        font-weight: 600;
        letter-spacing: 0.5px;
    }

    .w-full {
        width: 100%;
    }
    .text-center {
        text-align: center;
    }
    .mt-2 {
        margin-top: 16px;
    }

    .captcha-row {
        display: flex;
        gap: 8px;
        align-items: stretch;
    }

    .mock-captcha {
        background-color: #050505;
        border: 1px solid var(--border-focus);
        border-radius: var(--radius-sm);
        padding: 0 16px;
        display: flex;
        align-items: center;
        justify-content: center;
        font-size: 14px;
        letter-spacing: 3px;
        font-weight: 700;
        user-select: none;
        position: relative;
        overflow: hidden;
    }

    /* Mock noise pattern for captcha */
    .mock-captcha::before {
        content: "";
        position: absolute;
        top: 0;
        left: 0;
        right: 0;
        bottom: 0;
        background-image: repeating-linear-gradient(
            45deg,
            transparent,
            transparent 2px,
            rgba(255, 255, 255, 0.05) 2px,
            rgba(255, 255, 255, 0.05) 4px
        );
        pointer-events: none;
    }

    .btn-refresh {
        background: var(--bg-panel-hover);
        border: 1px solid var(--border-light);
        color: var(--text-secondary);
        border-radius: var(--radius-sm);
        cursor: pointer;
        padding: 0 12px;
        transition: all 0.2s;
    }

    .btn-refresh:hover {
        background-color: var(--border-focus);
        color: var(--text-primary);
    }
</style>
