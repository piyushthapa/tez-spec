<script lang="ts">
    import { page } from "$app/stores";
    import { onMount, onDestroy } from "svelte";
    import {
        createChart,
        type IChartApi,
        type ISeriesApi,
        ColorType,
        CrosshairMode,
        CandlestickSeries,
        HistogramSeries,
    } from "lightweight-charts";

    // ── Watchlist ──
    let watchlist = $state([
        { sym: "NABIL", ltp: 1245.0, chg: 25.0, pchg: 2.06, vol: 182000 },
        { sym: "NICA", ltp: 824.0, chg: 12.4, pchg: 1.53, vol: 245000 },
        { sym: "SCB", ltp: 678.0, chg: -8.2, pchg: -1.19, vol: 98000 },
        { sym: "NTC", ltp: 1120.0, chg: 5.6, pchg: 0.5, vol: 57000 },
        { sym: "NLIC", ltp: 1456.0, chg: -18.3, pchg: -1.24, vol: 135000 },
        { sym: "UPPER", ltp: 432.0, chg: 38.0, pchg: 9.64, vol: 560000 },
        { sym: "GBIME", ltp: 298.0, chg: 6.2, pchg: 2.12, vol: 321000 },
        { sym: "SBI", ltp: 456.0, chg: -3.4, pchg: -0.74, vol: 88000 },
        { sym: "ADBL", ltp: 382.0, chg: 8.9, pchg: 2.39, vol: 190000 },
        { sym: "EBL", ltp: 510.0, chg: -12.6, pchg: -2.41, vol: 145000 },
        { sym: "PRVU", ltp: 265.0, chg: 4.3, pchg: 1.65, vol: 420000 },
        { sym: "MNBBL", ltp: 412.0, chg: 0.8, pchg: 0.19, vol: 60000 },
        { sym: "API", ltp: 625.0, chg: 15.4, pchg: 2.53, vol: 235000 },
        { sym: "SHIVM", ltp: 543.0, chg: -7.6, pchg: -1.38, vol: 179000 },
        { sym: "NHPC", ltp: 87.0, chg: 7.8, pchg: 9.85, vol: 890000 },
    ]);
    let watchSearch = $state("");
    let filteredWatch = $derived(
        watchSearch
            ? watchlist.filter((w) =>
                  w.sym.toLowerCase().includes(watchSearch.toLowerCase()),
              )
            : watchlist,
    );

    // ── Active stock ──
    let activeSymbol = $state("NABIL");
    let activeStock = $derived(
        watchlist.find((w) => w.sym === activeSymbol) || watchlist[0],
    );

    // ── Generate realistic OHLCV data ──
    function generateOHLCV(basePx: number, sym: string) {
        const data: {
            time: string;
            open: number;
            high: number;
            low: number;
            close: number;
        }[] = [];
        const volData: { time: string; value: number; color: string }[] = [];
        let px = basePx * 0.88;
        let seed = 0;
        for (let i = 0; i < sym.length; i++) seed += sym.charCodeAt(i);
        for (let i = 0; i < 120; i++) {
            const d = new Date(2025, 0, 2);
            d.setDate(d.getDate() + i);
            if (d.getDay() === 0 || d.getDay() === 6) continue;
            const dateStr = d.toISOString().split("T")[0];
            seed = (seed * 9301 + 49297) % 233280;
            const rng = seed / 233280;
            const change = (rng - 0.47) * basePx * 0.025;
            const open = Math.round(px * 100) / 100;
            const close = Math.round((px + change) * 100) / 100;
            const high =
                Math.round(
                    (Math.max(open, close) + rng * basePx * 0.012) * 100,
                ) / 100;
            const low =
                Math.round(
                    (Math.min(open, close) - (1 - rng) * basePx * 0.012) * 100,
                ) / 100;
            const vol = Math.floor(20000 + rng * 180000);
            data.push({ time: dateStr, open, high, low, close });
            volData.push({
                time: dateStr,
                value: vol,
                color:
                    close >= open
                        ? "rgba(0,200,83,0.3)"
                        : "rgba(255,23,68,0.3)",
            });
            px = close;
        }
        return { candles: data, volumes: volData };
    }

    const chartDataMap: Record<string, ReturnType<typeof generateOHLCV>> = {};
    for (const w of watchlist) {
        chartDataMap[w.sym] = generateOHLCV(w.ltp, w.sym);
    }

    // ── Chart ──
    let chartContainer: HTMLDivElement;
    let chart: IChartApi | null = null;
    let candleSeries: ISeriesApi<"Candlestick"> | null = null;
    let volumeSeries: ISeriesApi<"Histogram"> | null = null;

    function initChart() {
        if (!chartContainer) return;
        if (chart) {
            chart.remove();
            chart = null;
        }
        const w = chartContainer.clientWidth;
        const h = chartContainer.clientHeight;
        chart = createChart(chartContainer, {
            width: w,
            height: h,
            layout: {
                background: { type: ColorType.Solid, color: "#0a0a0a" },
                textColor: "#888",
            },
            grid: {
                vertLines: { color: "rgba(255,255,255,0.03)" },
                horzLines: { color: "rgba(255,255,255,0.03)" },
            },
            crosshair: { mode: CrosshairMode.Normal },
            rightPriceScale: {
                borderColor: "rgba(255,255,255,0.08)",
                scaleMargins: { top: 0.05, bottom: 0.2 },
            },
            timeScale: {
                borderColor: "rgba(255,255,255,0.08)",
                timeVisible: false,
                secondsVisible: false,
            },
            handleScroll: true,
            handleScale: true,
        });
        candleSeries = chart.addSeries(CandlestickSeries, {
            upColor: "#00c853",
            downColor: "#ff1744",
            borderUpColor: "#00c853",
            borderDownColor: "#ff1744",
            wickUpColor: "#00c853",
            wickDownColor: "#ff1744",
        });
        volumeSeries = chart.addSeries(HistogramSeries, {
            priceFormat: { type: "volume" },
            priceScaleId: "volume",
        });
        volumeSeries!
            .priceScale()
            .applyOptions({ scaleMargins: { top: 0.85, bottom: 0 } });
        setChartData(activeSymbol);
        const ro = new ResizeObserver(() => {
            if (chart && chartContainer) {
                chart.applyOptions({
                    width: chartContainer.clientWidth,
                    height: chartContainer.clientHeight,
                });
            }
        });
        ro.observe(chartContainer);
    }

    function setChartData(sym: string) {
        const d = chartDataMap[sym];
        if (!d || !candleSeries || !volumeSeries) return;
        candleSeries.setData(d.candles as any);
        volumeSeries.setData(d.volumes as any);
        requestAnimationFrame(() => chart?.timeScale().fitContent());
    }

    $effect(() => {
        if (chart && activeSymbol) setChartData(activeSymbol);
    });
    onMount(() => {
        requestAnimationFrame(() => initChart());
    });
    onDestroy(() => {
        if (chart) {
            chart.remove();
            chart = null;
        }
    });

    $effect(() => {
        const addQ = $page.url.searchParams.get("add");
        if (addQ) {
            activeSymbol = addQ.toUpperCase();
            const u = new URL(window.location.href);
            u.searchParams.delete("add");
            window.history.replaceState({}, "", u);
        }
    });

    function selectSymbol(sym: string) {
        activeSymbol = sym;
    }

    // ── Order Entry ──
    let orderSide = $state<"BUY" | "SELL">("BUY");
    let orderType = $state("LIMIT");
    let orderQty = $state(100);
    let orderPrice = $derived(activeStock?.ltp || 0);
    let estAmount = $derived(orderQty * orderPrice);
    let commission = $derived(estAmount * 0.004);
    let dpCharge = 25;
    let totalCost = $derived(estAmount + commission + dpCharge);

    // ── Order Book ──
    const askBook = [
        { price: 1250.0, amt: 152, total: 0.002752 },
        { price: 1249.0, amt: 349, total: 0.021021 },
        { price: 1248.0, amt: 774, total: 0.890904 },
        { price: 1247.5, amt: 976, total: 0.102002 },
        { price: 1247.0, amt: 471, total: 0.010879 },
        { price: 1246.5, amt: 849, total: 0.1 },
        { price: 1246.0, amt: 656, total: 0.083221 },
        { price: 1245.5, amt: 130, total: 0.009835 },
    ];
    const bidBook = [
        { price: 1244.0, amt: 783, total: 0.102002 },
        { price: 1243.5, amt: 874, total: 0.010879 },
        { price: 1243.0, amt: 283, total: 0.1 },
        { price: 1242.0, amt: 714, total: 0.083221 },
        { price: 1241.5, amt: 578, total: 0.009835 },
        { price: 1241.0, amt: 213, total: 0.194218 },
        { price: 1240.5, amt: 714, total: 0.435211 },
        { price: 1240.0, amt: 230, total: 0.137586 },
    ];

    // ── Bottom Panel ──
    let bottomTab = $state<"open" | "history" | "trades" | "balances">("open");
    const openOrders = [
        {
            sym: "NABIL",
            type: "Limit",
            side: "Buy",
            price: 1240.0,
            amount: 100,
            filled: 0,
            total: 124000,
            status: "Open",
        },
        {
            sym: "SCB",
            type: "Limit",
            side: "Sell",
            price: 680.0,
            amount: 50,
            filled: 36,
            total: 34000,
            status: "Partial",
        },
        {
            sym: "NICA",
            type: "Market",
            side: "Buy",
            price: 824.0,
            amount: 200,
            filled: 0,
            total: 164800,
            status: "Open",
        },
        {
            sym: "SHIVM",
            type: "Limit",
            side: "Sell",
            price: 550.0,
            amount: 100,
            filled: 0,
            total: 55000,
            status: "Open",
        },
    ];
    const orderHistory = [
        {
            sym: "NABIL",
            type: "Limit",
            side: "Buy",
            price: 1200.0,
            amount: 50,
            filled: 100,
            total: 60000,
            time: "10:15:32",
        },
        {
            sym: "EBL",
            type: "Market",
            side: "Sell",
            price: 515.0,
            amount: 100,
            filled: 100,
            total: 51500,
            time: "10:42:11",
        },
        {
            sym: "UPPER",
            type: "Limit",
            side: "Buy",
            price: 400.0,
            amount: 200,
            filled: 100,
            total: 80000,
            time: "11:05:55",
        },
    ];
    const tradeHistoryList = [
        {
            sym: "NABIL",
            side: "Buy",
            price: 1200.0,
            amount: 50,
            fee: 240.0,
            total: 60240.0,
            time: "10:15:34",
        },
        {
            sym: "EBL",
            side: "Sell",
            price: 515.0,
            amount: 100,
            fee: 206.0,
            total: 51294.0,
            time: "10:42:15",
        },
    ];
    const balances = [
        {
            asset: "Cash (NPR)",
            available: 245000,
            locked: 124000,
            total: 369000,
        },
        { asset: "NABIL", available: 450, locked: 0, total: 450 },
        { asset: "SCB", available: 100, locked: 50, total: 150 },
        { asset: "NICA", available: 300, locked: 0, total: 300 },
        { asset: "SHIVM", available: 1000, locked: 100, total: 1100 },
    ];
    const liveTrades = [
        { price: 1245.0, amt: 144, time: "15:09:38", up: true },
        { price: 1244.5, amt: 972, time: "15:09:23", up: false },
        { price: 1245.0, amt: 445, time: "15:09:12", up: true },
        { price: 1243.0, amt: 642, time: "15:09:02", up: false },
        { price: 1244.0, amt: 892, time: "15:08:35", up: true },
        { price: 1244.5, amt: 586, time: "15:08:35", up: true },
        { price: 1245.0, amt: 898, time: "15:08:33", up: true },
        { price: 1243.5, amt: 290, time: "15:08:30", up: false },
        { price: 1244.0, amt: 833, time: "15:08:28", up: true },
        { price: 1243.5, amt: 833, time: "15:08:28", up: false },
        { price: 1244.0, amt: 147, time: "15:08:25", up: true },
        { price: 1243.0, amt: 147, time: "15:08:24", up: false },
    ];

    function fmtVol(n: number) {
        if (n >= 1000000) return (n / 1000000).toFixed(1) + "M";
        if (n >= 1000) return Math.round(n / 1000) + "K";
        return n.toString();
    }
</script>

<!-- ══════ MAIN GRID ══════ -->
<div
    class="grid grid-cols-1 lg:grid-cols-[220px_1fr_220px] lg:grid-rows-[1fr_320px] h-[calc(100%-24px)] bg-bg-app overflow-hidden"
>
    <!-- ══════ LEFT: WATCHLIST ══════ -->
    <aside
        class="hidden lg:flex flex-col bg-bg-panel border-r border-border-dim overflow-hidden"
    >
        <div class="p-1">
            <input
                type="text"
                bind:value={watchSearch}
                placeholder="Search symbol..."
                class="w-full bg-bg-input border border-border-dim text-text-primary px-2 py-1.5 text-[13px] font-mono outline-none focus:border-amber-dim"
            />
        </div>
        <div
            class="flex px-3 py-1.5 text-[11px] text-text-muted border-b border-border-dim tracking-wide font-mono"
        >
            <span class="flex-1">Pair</span>
            <span class="w-14 text-right">Volume</span>
            <span class="w-[72px] text-right">Price</span>
        </div>
        <div class="flex-1 overflow-y-auto">
            {#each filteredWatch as w}
                <button
                    class="flex w-full items-center px-3 py-1.5 text-[13px] font-mono border-none border-b border-b-white/[0.02] bg-transparent cursor-pointer text-left transition-colors hover:bg-bg-hover
            {activeSymbol === w.sym
                        ? '!bg-amber/[0.06] !border-l-2 !border-l-amber'
                        : ''}"
                    onclick={() => selectSymbol(w.sym)}
                >
                    <span class="flex-1 flex items-center gap-1">
                        <span
                            class={w.chg >= 0
                                ? "text-fin-green"
                                : "text-fin-red"}>★</span
                        >
                        <span class="text-text-primary font-medium"
                            >{w.sym}</span
                        >
                    </span>
                    <span class="w-14 text-right text-text-muted"
                        >{fmtVol(w.vol)}</span
                    >
                    <span
                        class="w-[72px] text-right flex flex-col items-end gap-px"
                    >
                        <span class="text-text-primary">{w.ltp.toFixed(0)}</span
                        >
                        <span
                            class="{w.pchg >= 0
                                ? 'text-fin-green'
                                : 'text-fin-red'} text-[10px]"
                            >{w.pchg > 0 ? "+" : ""}{w.pchg.toFixed(2)}%</span
                        >
                    </span>
                </button>
            {/each}
        </div>
    </aside>

    <!-- ══════ CENTER: Chart ══════ -->
    <div class="flex flex-col overflow-hidden min-h-0">
        <div
            class="flex items-center gap-1.5 px-3 py-1 bg-bg-panel border-b border-border-dim text-[13px] font-mono shrink-0"
        >
            <span class="font-semibold text-amber">{activeSymbol}</span>
            <span class="text-text-bright">{activeStock?.ltp.toFixed(2)}</span>
            <span
                class={activeStock && activeStock.chg >= 0
                    ? "text-fin-green"
                    : "text-fin-red"}
            >
                {activeStock && activeStock.chg > 0
                    ? "+"
                    : ""}{activeStock?.chg.toFixed(2)} ({activeStock &&
                activeStock.pchg > 0
                    ? "+"
                    : ""}{activeStock?.pchg.toFixed(2)}%)
            </span>
            <span class="flex-1"></span>
            {#each ["1D", "5D", "1M", "3M", "6M", "1Y", "All"] as tf}
                <span
                    class="px-1.5 py-0.5 text-[12px] cursor-pointer rounded-sm
          {tf === '1M'
                        ? 'bg-white/[0.08] text-text-bright'
                        : 'text-text-muted hover:text-text-primary'}">{tf}</span
                >
            {/each}
        </div>
        <div
            class="flex-1 min-h-0 bg-[#0a0a0a]"
            bind:this={chartContainer}
        ></div>
    </div>

    <!-- ══════ RIGHT: ORDER BOOK ══════ -->
    <aside
        class="hidden lg:flex flex-col bg-bg-panel border-l border-border-dim overflow-hidden text-[13px] font-mono"
    >
        <div
            class="flex justify-between px-3 py-1.5 text-[11px] text-text-muted border-b border-border-dim"
        >
            <span>Price</span><span class="text-right">Amt</span><span
                class="text-right">Total</span
            >
        </div>
        <div class="flex-1 overflow-y-auto flex flex-col justify-end">
            {#each askBook as a}
                <div
                    class="flex justify-between px-3 py-0.5 text-[13px] hover:bg-bg-hover"
                >
                    <span class="text-fin-red">{a.price.toFixed(2)}</span>
                    <span class="text-right">{a.amt}</span>
                    <span class="text-right text-text-muted"
                        >{a.total.toFixed(6)}</span
                    >
                </div>
            {/each}
        </div>
        <div
            class="flex items-center justify-center gap-2 px-2 py-1.5 border-y border-border-dim bg-bg-elevated"
        >
            <span class="text-fin-green text-sm font-bold"
                >{activeStock?.ltp.toFixed(2)}</span
            >
            <span class="text-fin-green text-[10px]"
                >▲ Rs {activeStock?.chg.toFixed(2)}</span
            >
        </div>
        <div class="flex-1 overflow-y-auto">
            {#each bidBook as b}
                <div
                    class="flex justify-between px-3 py-0.5 text-[13px] hover:bg-bg-hover"
                >
                    <span class="text-fin-green">{b.price.toFixed(2)}</span>
                    <span class="text-right">{b.amt}</span>
                    <span class="text-right text-text-muted"
                        >{b.total.toFixed(6)}</span
                    >
                </div>
            {/each}
        </div>
    </aside>

    <!-- ══════ BOTTOM: 3-panel ══════ -->
    <div
        class="lg:col-span-3 grid grid-cols-1 lg:grid-cols-[1fr_260px_260px] border-t border-border-dim bg-bg-panel overflow-hidden"
    >
        <!-- Orders Table -->
        <div
            class="flex flex-col overflow-hidden lg:border-r lg:border-border-dim"
        >
            <div
                class="flex justify-between items-center border-b border-border-dim px-4 shrink-0"
            >
                <div class="flex gap-1">
                    {#each [{ key: "open", label: `Open Orders (${openOrders.length})` }, { key: "history", label: "Orders History" }, { key: "trades", label: "Trade History" }, { key: "balances", label: "Balances" }] as tab}
                        <button
                            class="bg-transparent border-0 border-b-2 border-solid text-[13px] font-medium px-3.5 py-2.5 cursor-pointer font-sans transition-colors
                {bottomTab === tab.key
                                ? 'text-text-bright border-b-text-bright'
                                : 'text-text-muted border-b-transparent hover:text-text-primary'}"
                            onclick={() => (bottomTab = tab.key as any)}
                            >{tab.label}</button
                        >
                    {/each}
                </div>
                {#if bottomTab === "open"}
                    <button
                        class="bg-transparent border border-border-dim text-text-secondary text-[12px] font-semibold px-2.5 py-0.5 cursor-pointer font-sans hover:border-fin-red hover:text-fin-red"
                        >Cancel All</button
                    >
                {/if}
            </div>
            <div class="flex-1 overflow-y-auto font-mono">
                {#if bottomTab === "open"}
                    <table class="w-full border-collapse text-[13px]">
                        <thead
                            ><tr>
                                {#each ["Pair", "Type", "Side"] as h}<th
                                        class="text-left text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                        >{h}</th
                                    >{/each}
                                {#each ["Price", "Amount", "Filled %", "Total"] as h}<th
                                        class="text-right text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                        >{h}</th
                                    >{/each}
                                <th
                                    class="text-left text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                    >Trigger</th
                                >
                                <th
                                    class="text-center px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                ></th>
                            </tr></thead
                        >
                        <tbody>
                            {#each openOrders as o}
                                <tr class="group hover:bg-bg-hover">
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-text-primary font-medium"
                                        >{o.sym}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-text-muted"
                                        >{o.type}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] {o.side ===
                                        'Buy'
                                            ? 'text-fin-green'
                                            : 'text-fin-red'}">{o.side}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{o.price.toFixed(2)}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{o.amount}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right {o.filled >
                                        0
                                            ? 'text-amber'
                                            : 'text-text-muted'}"
                                        >{o.filled}%</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{o.total.toLocaleString()}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-text-muted"
                                        >—</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-center"
                                    >
                                        <button
                                            class="bg-transparent border-none text-text-muted cursor-pointer hover:text-fin-red"
                                            >✕</button
                                        >
                                    </td>
                                </tr>
                            {/each}
                        </tbody>
                    </table>
                {:else if bottomTab === "history"}
                    <table class="w-full border-collapse text-[13px]">
                        <thead
                            ><tr>
                                {#each ["Pair", "Type", "Side"] as h}<th
                                        class="text-left text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                        >{h}</th
                                    >{/each}
                                {#each ["Price", "Amount", "Filled %", "Total"] as h}<th
                                        class="text-right text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                        >{h}</th
                                    >{/each}
                                <th
                                    class="text-left text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                    >Time</th
                                >
                            </tr></thead
                        >
                        <tbody>
                            {#each orderHistory as o}
                                <tr class="hover:bg-bg-hover">
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] font-medium"
                                        >{o.sym}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-text-muted"
                                        >{o.type}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] {o.side ===
                                        'Buy'
                                            ? 'text-fin-green'
                                            : 'text-fin-red'}">{o.side}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{o.price.toFixed(2)}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{o.amount}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right text-fin-green"
                                        >{o.filled}%</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{o.total.toLocaleString()}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-text-muted"
                                        >{o.time}</td
                                    >
                                </tr>
                            {/each}
                        </tbody>
                    </table>
                {:else if bottomTab === "trades"}
                    <table class="w-full border-collapse text-[13px]">
                        <thead
                            ><tr>
                                {#each ["Pair", "Side"] as h}<th
                                        class="text-left text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                        >{h}</th
                                    >{/each}
                                {#each ["Price", "Amount", "Fee", "Total"] as h}<th
                                        class="text-right text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                        >{h}</th
                                    >{/each}
                                <th
                                    class="text-left text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                    >Time</th
                                >
                            </tr></thead
                        >
                        <tbody>
                            {#each tradeHistoryList as t}
                                <tr class="hover:bg-bg-hover">
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] font-medium"
                                        >{t.sym}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] {t.side ===
                                        'Buy'
                                            ? 'text-fin-green'
                                            : 'text-fin-red'}">{t.side}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{t.price.toFixed(2)}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{t.amount}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right text-text-muted"
                                        >{t.fee.toFixed(2)}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{t.total.toLocaleString()}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-text-muted"
                                        >{t.time}</td
                                    >
                                </tr>
                            {/each}
                        </tbody>
                    </table>
                {:else if bottomTab === "balances"}
                    <table class="w-full border-collapse text-[13px]">
                        <thead
                            ><tr>
                                <th
                                    class="text-left text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                    >Asset</th
                                >
                                {#each ["Available", "Locked", "Total"] as h}<th
                                        class="text-right text-text-muted text-[12px] font-medium px-3 py-1.5 border-b border-border-dim sticky top-0 bg-bg-panel"
                                        >{h}</th
                                    >{/each}
                            </tr></thead
                        >
                        <tbody>
                            {#each balances as b}
                                <tr class="hover:bg-bg-hover">
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] font-medium"
                                        >{b.asset}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right"
                                        >{b.available.toLocaleString()}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right text-amber"
                                        >{b.locked.toLocaleString()}</td
                                    >
                                    <td
                                        class="px-3 py-1.5 border-b border-white/[0.02] text-right text-text-bright"
                                        >{b.total.toLocaleString()}</td
                                    >
                                </tr>
                            {/each}
                        </tbody>
                    </table>
                {/if}
            </div>
        </div>

        <!-- Order Entry -->
        <div
            class="flex flex-col overflow-hidden lg:border-r lg:border-border-dim"
        >
            <div class="flex border-b border-border-dim">
                {#each [{ key: "LIMIT", label: "Limit" }, { key: "MARKET", label: "Market" }, { key: "STOP", label: "Stop" }] as ot}
                    <button
                        class="flex-1 bg-transparent border-0 border-b-2 border-solid text-[13px] font-medium py-2.5 px-3 cursor-pointer font-sans text-center
              {orderType === ot.key
                            ? 'text-text-bright border-b-text-bright'
                            : 'text-text-muted border-b-transparent hover:text-text-primary'}"
                        onclick={() => (orderType = ot.key)}>{ot.label}</button
                    >
                {/each}
            </div>
            <div
                class="flex justify-between items-center px-3 py-1.5 border-b border-border-dim font-mono"
            >
                <span class="text-amber font-semibold">{activeSymbol}</span>
                <div class="flex gap-0.5">
                    <button
                        class="px-3 py-1 border-none font-sans text-[12px] font-bold tracking-wide cursor-pointer transition-colors
            {orderSide === 'BUY'
                            ? 'bg-fin-green text-black'
                            : 'bg-bg-elevated text-text-muted'}"
                        onclick={() => (orderSide = "BUY")}>BUY</button
                    >
                    <button
                        class="px-3 py-1 border-none font-sans text-[12px] font-bold tracking-wide cursor-pointer transition-colors
            {orderSide === 'SELL'
                            ? 'bg-fin-red text-black'
                            : 'bg-bg-elevated text-text-muted'}"
                        onclick={() => (orderSide = "SELL")}>SELL</button
                    >
                </div>
            </div>
            <div
                class="p-3 flex flex-col gap-2.5 flex-1 overflow-y-auto font-mono"
            >
                {#if orderType !== "MARKET"}
                    <div class="flex flex-col gap-0.5">
                        <span class="text-[12px] text-text-muted tracking-wide"
                            >Price</span
                        >
                        <input
                            type="number"
                            value={orderPrice.toFixed(2)}
                            class="bg-bg-input border border-border-dim text-text-primary px-2 py-1.5 font-mono text-sm outline-none w-full focus:border-amber-dim"
                        />
                    </div>
                {/if}
                <div class="flex flex-col gap-0.5">
                    <span class="text-[12px] text-text-muted tracking-wide"
                        >Amount</span
                    >
                    <input
                        type="number"
                        bind:value={orderQty}
                        class="bg-bg-input border border-border-dim text-text-primary px-2 py-1.5 font-mono text-sm outline-none w-full focus:border-amber-dim"
                    />
                </div>
                {#if orderType === "STOP"}
                    <div class="flex flex-col gap-0.5">
                        <span class="text-[12px] text-text-muted tracking-wide"
                            >Stop Price</span
                        >
                        <input
                            type="number"
                            value={orderPrice.toFixed(2)}
                            class="bg-bg-input border border-border-dim text-text-primary px-2 py-1.5 font-mono text-sm outline-none w-full focus:border-amber-dim"
                        />
                    </div>
                {/if}
                <div class="py-0.5">
                    <div class="h-1 bg-border-dim rounded-sm relative">
                        <div
                            class="h-full bg-fin-green rounded-sm"
                            style="width:25%;"
                        ></div>
                    </div>
                    <div
                        class="flex justify-between text-[10px] text-text-muted mt-0.5"
                    >
                        <span>0%</span><span>25%</span><span>50%</span><span
                            >75%</span
                        ><span>100%</span>
                    </div>
                </div>
                <div class="flex flex-col gap-0.5">
                    <span class="text-[12px] text-text-muted tracking-wide"
                        >Total</span
                    >
                    <div
                        class="text-base font-bold py-0.5 {orderSide === 'BUY'
                            ? 'text-fin-green'
                            : 'text-fin-red'}"
                    >
                        Rs {totalCost.toLocaleString("en-US", {
                            minimumFractionDigits: 2,
                        })}
                    </div>
                </div>
                <button
                    class="py-2 border-none font-sans text-sm font-bold tracking-wide cursor-pointer transition-all
          {orderSide === 'BUY'
                        ? 'bg-fin-green text-black hover:shadow-[0_0_15px_rgba(0,200,83,0.3)]'
                        : 'bg-fin-red text-black hover:shadow-[0_0_15px_rgba(255,23,68,0.3)]'}"
                >
                    {orderSide}
                    {activeSymbol}
                </button>
            </div>
        </div>

        <!-- Trade History -->
        <div class="flex flex-col overflow-hidden text-[13px] font-mono">
            <div
                class="flex justify-between items-center px-3 py-1.5 border-b border-border-dim text-text-secondary"
            >
                <span>Trade history</span>
                <div class="flex gap-1">
                    <span
                        class="px-2 py-0.5 text-[12px] cursor-pointer border-0 border-b-2 border-solid text-text-bright border-b-text-bright"
                        >Market</span
                    >
                    <span
                        class="px-2 py-0.5 text-[12px] cursor-pointer border-0 border-b-2 border-solid text-text-muted border-b-transparent hover:text-text-primary"
                        >Yours</span
                    >
                </div>
            </div>
            <div
                class="flex justify-between px-3 py-1.5 text-[11px] text-text-muted border-b border-border-dim"
            >
                <span>Price</span><span class="text-right">Amount</span><span
                    class="text-right">Time</span
                >
            </div>
            <div class="flex-1 overflow-y-auto">
                {#each liveTrades as t}
                    <div
                        class="flex justify-between px-3 py-1 text-[13px] hover:bg-bg-hover"
                    >
                        <span class={t.up ? "text-fin-green" : "text-fin-red"}
                            >{t.price.toFixed(2)}</span
                        >
                        <span class="text-right">{t.amt}</span>
                        <span class="text-right text-text-muted">{t.time}</span>
                    </div>
                {/each}
            </div>
        </div>
    </div>
</div>

<!-- Status Bar -->
<div
    class="flex items-center gap-2 px-3 h-6 bg-bg-panel border-t border-border-dim text-[11px] font-mono shrink-0"
>
    <span class="text-text-muted">NEPSE</span>
    <span class="text-fin-green">● MARKET OPEN</span>
    <span class="w-px h-2.5 bg-border-bright"></span>
    <span class="text-text-muted"
        >Turnover: <span class="text-amber">Rs 4.82B</span></span
    >
    <span class="w-px h-2.5 bg-border-bright"></span>
    <span class="text-text-muted"
        >Traded: <span class="text-amber">12.8M</span></span
    >
    <span class="w-px h-2.5 bg-border-bright"></span>
    <span class="text-text-muted"
        >Txns: <span class="text-amber">48,293</span></span
    >
    <span class="flex-1"></span>
    <span class="text-text-muted"
        >Latency: <span class="text-fin-green">12ms</span></span
    >
    <span class="w-px h-2.5 bg-border-bright"></span>
    <span class="text-text-muted">v1.0.0</span>
</div>
