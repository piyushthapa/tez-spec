<script lang="ts">
    import { onMount, onDestroy } from "svelte";

    let portfolioValue = $state(1250430.5);
    let todaysGain = $state(15400.0);
    let gainPercent = $derived(
        (todaysGain / (portfolioValue - todaysGain)) * 100,
    );

    let openOrders = $state([
        {
            id: "1",
            symbol: "NABIL",
            side: "BUY",
            qty: 100,
            price: 560.0,
            status: "OPEN",
            ltp: 558.0,
        },
        {
            id: "2",
            symbol: "HRL",
            side: "SELL",
            qty: 50,
            price: 780.0,
            status: "PARTIAL",
            ltp: 780.0,
        },
        {
            id: "3",
            symbol: "NICA",
            side: "BUY",
            qty: 200,
            price: 250.0,
            status: "OPEN",
            ltp: 245.0,
        },
    ]);

    let wishlist = $state([
        { symbol: "NICA", ltp: 245.0, change: 5.5, pChange: 2.3 },
        { symbol: "CIT", ltp: 2100.0, change: -15.0, pChange: -0.71 },
        { symbol: "SHIVM", ltp: 510.5, change: 1.5, pChange: 0.29 },
        { symbol: "HDL", ltp: 1840.0, change: -5.0, pChange: -0.27 },
    ]);

    let simInterval: number;

    onMount(() => {
        // Simulate live market fluctuations
        simInterval = window.setInterval(() => {
            wishlist = wishlist.map((item) => {
                const tick = (Math.random() - 0.5) * 2;
                const newLtp = item.ltp + tick;
                const newChange = item.change + tick;
                const newPChange = (newChange / (item.ltp - item.change)) * 100;
                return {
                    ...item,
                    ltp: newLtp,
                    change: newChange,
                    pChange: newPChange,
                };
            });

            portfolioValue += (Math.random() - 0.4) * 100;
            todaysGain += (Math.random() - 0.4) * 100;
        }, 2000);
    });

    onDestroy(() => {
        if (simInterval) clearInterval(simInterval);
    });

    function formatMoney(num: number) {
        return `Rs ${num.toLocaleString("en-US", { minimumFractionDigits: 2, maximumFractionDigits: 2 })}`;
    }
</script>

<div class="dashboard-container">
    <div class="widget portfolio-summary panel">
        <div class="panel-title">
            PORTFOLIO EQUITY
            <span class="text-amber" style="font-size: 14px;">●</span>
        </div>
        <div class="widget-content portfolio-content">
            <div
                class="equity-large mono {todaysGain >= 0
                    ? 'text-gain glow-gain'
                    : 'text-loss glow-loss'}"
            >
                {formatMoney(portfolioValue)}
            </div>
            <div class="equity-sub">
                <span class="text-secondary text-sm">DAY'S RETURN</span>
                <span
                    class="mono {todaysGain >= 0 ? 'text-gain' : 'text-loss'}"
                >
                    {todaysGain >= 0 ? "▲" : "▼"}
                    {formatMoney(Math.abs(todaysGain))} ({gainPercent > 0
                        ? "+"
                        : ""}{gainPercent.toFixed(2)}%)
                </span>
            </div>

            <div class="divider mt-lg mb-lg"></div>

            <div class="stat-grid">
                <div class="stat-box">
                    <span class="text-muted text-xs label">CASH BALANCE</span>
                    <span class="mono text-primary value">Rs 145,000.00</span>
                </div>
                <div class="stat-box">
                    <span class="text-muted text-xs label">MARGIN USED</span>
                    <span class="mono text-primary value">Rs 0.00</span>
                </div>
            </div>
        </div>
    </div>

    <div class="widget open-orders panel">
        <div class="panel-title">
            <span>WORKING ORDERS (3)</span>
            <a href="/trades" class="btn-modern">VIEW ALL</a>
        </div>
        <div class="widget-content p-0 relative">
            <table class="data-table">
                <thead>
                    <tr>
                        <th>SYM</th>
                        <th>SIDE</th>
                        <th>QTY</th>
                        <th class="text-right">PRICE</th>
                        <th class="text-right">LTP</th>
                        <th>STATUS</th>
                    </tr>
                </thead>
                <tbody>
                    {#each openOrders as order}
                        <tr>
                            <td class="text-primary fw-600">{order.symbol}</td>
                            <td>
                                <span
                                    class="badge {order.side === 'BUY'
                                        ? 'bg-gain'
                                        : 'bg-loss'}">{order.side}</span
                                >
                            </td>
                            <td class="mono text-primary">{order.qty}</td>
                            <td class="mono text-right text-primary"
                                >{order.price.toFixed(2)}</td
                            >
                            <td
                                class="mono text-right {order.ltp >= order.price
                                    ? 'text-gain'
                                    : 'text-loss'}">{order.ltp.toFixed(2)}</td
                            >
                            <td
                                ><span class="text-amber fw-500 text-xs"
                                    >{order.status}</span
                                ></td
                            >
                        </tr>
                    {/each}
                </tbody>
            </table>
        </div>
    </div>

    <div class="widget wishlist panel">
        <div class="panel-title">MARKET WATCH</div>
        <div class="widget-content p-0 relative">
            <table class="data-table mono">
                <thead>
                    <tr>
                        <th>SYM</th>
                        <th class="text-right">LTP</th>
                        <th class="text-right">CHG</th>
                        <th class="text-right">%CHG</th>
                    </tr>
                </thead>
                <tbody>
                    {#each wishlist as item}
                        <tr class="flash-trigger">
                            <td class="text-primary fw-600 font-sans"
                                >{item.symbol}</td
                            >
                            <td
                                class="text-right {item.change >= 0
                                    ? 'text-gain'
                                    : 'text-loss'}">{item.ltp.toFixed(2)}</td
                            >
                            <td
                                class="text-right {item.change >= 0
                                    ? 'text-gain'
                                    : 'text-loss'}"
                            >
                                {item.change > 0
                                    ? "+"
                                    : ""}{item.change.toFixed(2)}
                            </td>
                            <td class="text-right">
                                <span
                                    class="badge {item.change >= 0
                                        ? 'bg-gain'
                                        : 'bg-loss'}"
                                >
                                    {item.pChange > 0
                                        ? "+"
                                        : ""}{item.pChange.toFixed(2)}%
                                </span>
                            </td>
                        </tr>
                    {/each}
                </tbody>
            </table>
        </div>
    </div>
</div>

<style>
    .dashboard-container {
        display: grid;
        grid-template-columns: 350px 1fr;
        grid-template-rows: auto 1fr;
        gap: var(--gap-lg);
        padding: var(--gap-lg);
        height: 100%;
        background-color: var(--bg-app);
    }

    .widget {
        overflow: hidden;
    }
    .portfolio-summary {
        grid-column: 1 / 2;
        grid-row: 1 / 2;
    }
    .open-orders {
        grid-column: 2 / 3;
        grid-row: 1 / 3;
    }
    .wishlist {
        grid-column: 1 / 2;
        grid-row: 2 / 3;
    }

    .p-0 {
        padding: 0 !important;
    }
    .text-right {
        text-align: right !important;
    }
    .text-xs {
        font-size: 10px;
    }
    .text-sm {
        font-size: 11px;
    }
    .fw-500 {
        font-weight: 500;
    }
    .fw-600 {
        font-weight: 600;
    }
    .font-sans {
        font-family: var(--font-family-sans);
    }
    .mt-lg {
        margin-top: 16px;
    }
    .mb-lg {
        margin-bottom: 16px;
    }
    .relative {
        position: relative;
    }

    /* Portfolio Specific */
    .portfolio-content {
        display: flex;
        flex-direction: column;
        justify-content: center;
    }

    .equity-large {
        font-size: 32px;
        font-weight: 700;
        margin-bottom: 4px;
        letter-spacing: -0.5px;
    }

    .glow-gain {
        text-shadow: 0 0 20px rgba(0, 230, 118, 0.4);
    }
    .glow-loss {
        text-shadow: 0 0 20px rgba(255, 23, 68, 0.4);
    }

    .equity-sub {
        display: flex;
        justify-content: space-between;
        align-items: center;
        background: rgba(255, 255, 255, 0.03);
        padding: 8px 12px;
        border-radius: var(--radius-sm);
    }

    .divider {
        height: 1px;
        background: linear-gradient(
            90deg,
            transparent,
            var(--border-focus),
            transparent
        );
    }

    .stat-grid {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: var(--gap-md);
    }

    .stat-box {
        display: flex;
        flex-direction: column;
        background: rgba(0, 0, 0, 0.2);
        padding: 10px;
        border-radius: var(--radius-sm);
        border: 1px solid var(--border-light);
    }

    .stat-box .label {
        margin-bottom: 4px;
    }
    .stat-box .value {
        font-size: 14px;
    }

    /* Badges */
    .badge {
        padding: 2px 6px;
        border-radius: 4px;
        font-size: 10px;
        font-weight: 600;
        letter-spacing: 0.5px;
    }
</style>
