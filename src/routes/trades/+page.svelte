<script lang="ts">
    // Mock Orders Data
    const orders = [
        {
            id: "O-8849",
            time: "10:15:32",
            symbol: "NABIL",
            side: "BUY",
            qty: 100,
            execQty: 0,
            price: 560.0,
            type: "LIMIT",
            status: "OPEN",
        },
        {
            id: "O-8850",
            time: "10:42:11",
            symbol: "HRL",
            side: "SELL",
            qty: 50,
            execQty: 20,
            price: 780.0,
            type: "LIMIT",
            status: "PARTIAL",
        },
        {
            id: "O-8851",
            time: "11:05:55",
            symbol: "NICA",
            side: "BUY",
            qty: 200,
            execQty: 200,
            price: 250.0,
            type: "MARKET",
            status: "COMPLETED",
        },
        {
            id: "O-8852",
            time: "11:30:00",
            symbol: "CIT",
            side: "SELL",
            qty: 10,
            execQty: 0,
            price: 2150.0,
            type: "LIMIT",
            status: "REJECTED",
        },
    ];

    let filter = $state("ALL");

    let filteredOrders = $derived(
        filter === "ALL"
            ? orders
            : orders.filter((o) => {
                  if (filter === "ACTIVE")
                      return o.status === "OPEN" || o.status === "PARTIAL";
                  if (filter === "COMPLETED") return o.status === "COMPLETED";
                  return true;
              }),
    );

    function getStatusClass(status: string) {
        if (status === "COMPLETED") return "text-gain";
        if (status === "REJECTED" || status === "CANCELLED") return "text-loss";
        return "text-amber";
    }
</script>

<div class="trades-container">
    <div class="header-row panel">
        <div class="panel-title" style="border:none; padding-bottom: 0;">
            <div>
                <h2
                    style="font-size: 16px; margin: 0; color: var(--text-primary);"
                >
                    ORDER BLOTTER
                </h2>
                <span
                    class="text-muted"
                    style="font-size: 11px; font-weight: 400; font-family: var(--font-family-mono);"
                    >TODAY'S EXECUTIONS & WORKING ORDERS</span
                >
            </div>

            <div class="filters mono">
                <button
                    class="btn-modern {filter === 'ALL' ? 'active' : ''}"
                    onclick={() => (filter = "ALL")}>ALL</button
                >
                <button
                    class="btn-modern {filter === 'ACTIVE' ? 'active' : ''}"
                    onclick={() => (filter = "ACTIVE")}
                    >WORKING ({orders.filter(
                        (o) => o.status === "OPEN" || o.status === "PARTIAL",
                    ).length})</button
                >
                <button
                    class="btn-modern {filter === 'COMPLETED' ? 'active' : ''}"
                    onclick={() => (filter = "COMPLETED")}>FILLED</button
                >
            </div>
        </div>
    </div>

    <div class="orders-table panel mt-large flex-grow">
        <div class="widget-content p-0" style="overflow-x: auto;">
            <table class="data-table mono w-full">
                <thead>
                    <tr>
                        <th>ORDER ID</th>
                        <th>TIME</th>
                        <th>SYMBOL</th>
                        <th>SIDE</th>
                        <th class="text-right">QTY</th>
                        <th class="text-right">EXEC QTY</th>
                        <th class="text-right">PRICE</th>
                        <th>TYPE</th>
                        <th>STATUS</th>
                        <th class="text-center">ACTION</th>
                    </tr>
                </thead>
                <tbody>
                    {#each filteredOrders as o}
                        <tr>
                            <td class="text-muted" style="font-size: 11px;"
                                >{o.id}</td
                            >
                            <td class="text-muted" style="font-size: 11px;"
                                >{o.time}</td
                            >
                            <td
                                class="text-primary"
                                style="font-weight: 600; font-family: var(--font-family-sans); font-size: 13px;"
                                >{o.symbol}</td
                            >
                            <td>
                                <span
                                    class="badge {o.side === 'BUY'
                                        ? 'bg-gain'
                                        : 'bg-loss'}">{o.side}</span
                                >
                            </td>
                            <td class="text-right text-primary">{o.qty}</td>
                            <td
                                class="text-right {o.execQty > 0
                                    ? 'text-amber'
                                    : 'text-muted'}">{o.execQty}</td
                            >
                            <td class="text-right text-primary"
                                >{o.price.toFixed(2)}</td
                            >
                            <td class="text-muted" style="font-size: 11px;"
                                >{o.type}</td
                            >
                            <td
                                class={getStatusClass(o.status)}
                                style="font-size: 11px; font-weight: 600;"
                                >{o.status}</td
                            >
                            <td class="text-center">
                                {#if o.status === "OPEN" || o.status === "PARTIAL"}
                                    <button class="btn-cancel text-loss"
                                        >CANCEL</button
                                    >
                                {:else}
                                    <span class="text-muted">-</span>
                                {/if}
                            </td>
                        </tr>
                    {/each}
                    {#if filteredOrders.length === 0}
                        <tr>
                            <td
                                colspan="10"
                                class="text-center text-muted p-large"
                                >NO ORDERS FOUND FOR INTRA-DAY FILTER</td
                            >
                        </tr>
                    {/if}
                </tbody>
            </table>
        </div>
    </div>
</div>

<style>
    .trades-container {
        padding: var(--gap-lg);
        height: 100%;
        display: flex;
        flex-direction: column;
        background-color: var(--bg-app);
    }

    .header-row {
        padding-bottom: 16px;
    }

    .filters {
        display: flex;
        gap: 8px;
    }

    .btn-modern {
        padding: 6px 12px;
        font-size: 11px;
        background: transparent;
    }

    .btn-modern.active {
        background-color: rgba(255, 255, 255, 0.1);
        color: var(--text-primary);
        border-color: var(--text-primary);
    }

    .mt-large {
        margin-top: 16px;
    }
    .p-large {
        padding: 32px !important;
    }
    .p-0 {
        padding: 0 !important;
    }
    .flex-grow {
        flex-grow: 1;
        overflow: hidden;
        display: flex;
        flex-direction: column;
    }
    .text-right {
        text-align: right !important;
    }
    .text-center {
        text-align: center !important;
    }
    .w-full {
        width: 100%;
    }

    .badge {
        padding: 2px 6px;
        border-radius: 4px;
        font-size: 10px;
        font-weight: 600;
        letter-spacing: 0.5px;
    }

    .bg-gain {
        background-color: var(--color-gain-bg);
        color: var(--color-gain);
    }
    .bg-loss {
        background-color: var(--color-loss-bg);
        color: var(--color-loss);
    }

    .btn-cancel {
        background: rgba(255, 23, 68, 0.1);
        border: 1px solid rgba(255, 23, 68, 0.3);
        border-radius: var(--radius-sm);
        font-size: 10px;
        font-family: inherit;
        cursor: pointer;
        padding: 4px 8px;
        font-weight: 600;
        transition: all 0.2s ease;
    }

    .btn-cancel:hover {
        background: var(--color-loss);
        color: #000;
    }
</style>
