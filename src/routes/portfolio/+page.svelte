<script lang="ts">
    const holdings = [
        { symbol: "CIT", qty: 100, avgPrice: 1950.0, ltp: 2100.0 },
        { symbol: "NABIL", qty: 500, avgPrice: 600.0, ltp: 558.0 },
        { symbol: "SHIVM", qty: 1000, avgPrice: 480.0, ltp: 510.5 },
        { symbol: "PCAL", qty: 250, avgPrice: 220.0, ltp: 235.0 },
    ];

    let totalInvestment = 0;
    let totalCurrentValue = 0;

    holdings.forEach((h) => {
        h.investment = h.qty * h.avgPrice;
        h.currValue = h.qty * h.ltp;
        h.profit = h.currValue - h.investment;
        h.profitPct = (h.profit / h.investment) * 100;

        totalInvestment += h.investment;
        totalCurrentValue += h.currValue;
    });

    let totalProfit = totalCurrentValue - totalInvestment;
    let totalProfitPct = (totalProfit / totalInvestment) * 100;

    function fmt(n: number) {
        return n.toLocaleString("en-US", {
            minimumFractionDigits: 2,
            maximumFractionDigits: 2,
        });
    }
</script>

<div class="portfolio-container">
    <div class="header-row panel">
        <div class="panel-title" style="border:none; padding-bottom: 0;">
            <div>
                <h2
                    style="font-size: 16px; margin: 0; color: var(--text-primary);"
                >
                    PORTFOLIO HOLDINGS
                </h2>
                <span
                    class="text-muted"
                    style="font-size: 11px; font-weight: 400; font-family: var(--font-family-mono);"
                    >TOTAL POSITIONS ({holdings.length})</span
                >
            </div>

            <div class="summary-stats mono">
                <div class="stat">
                    <span class="text-muted text-xs">TOTAL INVESTMENT</span>
                    <span class="text-primary font-lg"
                        >Rs {fmt(totalInvestment)}</span
                    >
                </div>
                <div class="stat divider-l">
                    <span class="text-muted text-xs">CURRENT VALUE</span>
                    <span class="text-amber font-lg"
                        >Rs {fmt(totalCurrentValue)}</span
                    >
                </div>
                <div class="stat divider-l">
                    <span class="text-muted text-xs">UNREALIZED P/L</span>
                    <span
                        class="font-lg {totalProfit >= 0
                            ? 'text-gain'
                            : 'text-loss'}"
                    >
                        {totalProfit > 0 ? "▲" : "▼"}
                        {fmt(Math.abs(totalProfit))}
                        <span
                            class="badge {totalProfit >= 0
                                ? 'bg-gain'
                                : 'bg-loss'} ml-1"
                        >
                            {totalProfitPct > 0
                                ? "+"
                                : ""}{totalProfitPct.toFixed(2)}%
                        </span>
                    </span>
                </div>
            </div>
        </div>
    </div>

    <div class="holdings-table panel mt-large flex-grow">
        <div class="widget-content p-0" style="overflow-x: auto;">
            <table class="data-table mono w-full">
                <thead>
                    <tr>
                        <th>SYMBOL</th>
                        <th class="text-right">QTY</th>
                        <th class="text-right">AVG PRICE</th>
                        <th class="text-right">LTP</th>
                        <th class="text-right">INVESTMENT</th>
                        <th class="text-right">CURRENT VAL</th>
                        <th class="text-right">PROFIT/LOSS</th>
                        <th class="text-right">% RETURN</th>
                        <th class="text-center">ACTION</th>
                    </tr>
                </thead>
                <tbody>
                    {#each holdings as h}
                        <tr>
                            <td
                                class="text-primary"
                                style="font-weight: 600; font-family: var(--font-family-sans); font-size: 13px;"
                                >{h.symbol}</td
                            >
                            <td class="text-right">{h.qty}</td>
                            <td class="text-right text-muted"
                                >{fmt(h.avgPrice)}</td
                            >
                            <td
                                class="text-right text-primary"
                                style="font-weight: 500;">{fmt(h.ltp)}</td
                            >
                            <td class="text-right text-muted"
                                >{fmt(h.investment)}</td
                            >
                            <td class="text-right text-primary"
                                >{fmt(h.currValue)}</td
                            >
                            <td
                                class="text-right {h.profit >= 0
                                    ? 'text-gain'
                                    : 'text-loss'}"
                            >
                                {h.profit > 0 ? "+" : ""}{fmt(h.profit)}
                            </td>
                            <td class="text-right">
                                <span
                                    class="badge {h.profitPct >= 0
                                        ? 'bg-gain'
                                        : 'bg-loss'}"
                                >
                                    {h.profitPct > 0
                                        ? "+"
                                        : ""}{h.profitPct.toFixed(2)}%
                                </span>
                            </td>
                            <td class="text-center">
                                <a
                                    href="/markets?add={h.symbol}"
                                    class="btn-modern"
                                    style="padding: 4px 10px; font-size: 10px;"
                                    >TRADE</a
                                >
                            </td>
                        </tr>
                    {/each}
                </tbody>
            </table>
        </div>
    </div>
</div>

<style>
    .portfolio-container {
        padding: var(--gap-lg);
        height: 100%;
        display: flex;
        flex-direction: column;
        background-color: var(--bg-app);
    }

    .header-row {
        padding-bottom: 16px;
    }

    .summary-stats {
        display: flex;
        align-items: center;
    }

    .stat {
        display: flex;
        flex-direction: column;
        align-items: flex-end;
        padding: 0 24px;
    }

    .divider-l {
        border-left: 1px solid var(--border-light);
    }

    .mt-large {
        margin-top: 16px;
    }
    .ml-1 {
        margin-left: 8px;
    }
    .flex-grow {
        flex-grow: 1;
    }
    .text-right {
        text-align: right !important;
    }
    .text-center {
        text-align: center !important;
    }
    .text-xs {
        font-size: 10px;
        letter-spacing: 0.5px;
    }
    .font-lg {
        font-size: 16px;
        font-weight: 600;
        margin-top: 4px;
    }
    .w-full {
        width: 100%;
    }
    .p-0 {
        padding: 0 !important;
    }

    .badge {
        padding: 2px 6px;
        border-radius: 4px;
        font-size: 11px;
        font-weight: 600;
    }

    .bg-gain {
        background-color: var(--color-gain-bg);
        color: var(--color-gain);
    }
    .bg-loss {
        background-color: var(--color-loss-bg);
        color: var(--color-loss);
    }
</style>
