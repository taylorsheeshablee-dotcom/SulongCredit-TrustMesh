export type MvpRecord = { id: string; name: string; primary: string; region: string; status: string; amount: string; hash: string; fields: readonly string[] };
export type ProjectConfig = typeof project;
export const project = {
  logo: { mark: "SC", symbol: "loan", label: "Stellar credit mark" },
  title: "SulongCredit TrustMesh",
  product: "SulongCredit TrustMesh",
  subtitle: "A Soroban microloan escrow network for transparent borrower requests, lender funding, repayment schedules, and portable credit history.",
  impact: "Borrowers can access fairer credit and build repayment history while lenders receive immutable terms and repayment visibility.",
  problem: "Many small Filipino borrowers rely on predatory lenders because formal lenders lack trusted low-cost credit data and enforceable microloan terms.",
  accent: "#b45309",
  asset: "PHPC loan principal and repayments through SAC planning; XLM for fees",
  rail: "MPP Channel for high-frequency underwriting and agentic credit scoring calls",
  contract: "MicroloanEscrow",
  users: ["Borrower", "Community lender", "Program partner", "Arbitrator"],
  metrics: [
    { value: "3-5%", label: "target monthly rate range" },
    { value: "100%", label: "immutable terms after borrower acceptance" },
    { value: "24h", label: "funding target for qualified requests" }
  ],
  features: [
    "Loan request with purpose hash, principal, term, and interest cap",
    "Lender funding escrow with borrower acceptance",
    "Automated repayment schedule and installment tracking",
    "Early repayment without penalty",
    "Portable credit receipt export for future lenders"
  ],
  workflow: [
    { title: "Request loan", body: "Borrower signs principal, purpose, term, repayment wallet, and consent to export repayment receipts." },
    { title: "Fund escrow", body: "Matched lender funds the loan into Soroban after reviewing risk and terms." },
    { title: "Disburse principal", body: "Contract releases funds only after borrower acceptance and stores immutable schedule metadata." },
    { title: "Record repayments", body: "Repayments update outstanding balance, lender receipts, and borrower credit history." }
  ],
  records: [
    { id: "CREDIT-NCR-2109", name: "Alma Bakery", primary: "Inventory restock", region: "Manila", status: "Current", amount: "PHPC 18000", hash: "080f4b9c2a7e1d6a0b3c8d9e2f5a1b7c0d3e4f6a8b9c1d2e3f4a5b6c7d8e9", fields: ["Alma Bakery", "Inventory restock", "Manila", "PHPC 18000"] },
    { id: "CREDIT-ILO-7002", name: "Jun Repair Shop", primary: "Tools purchase", region: "Iloilo", status: "Funded", amount: "PHPC 9000", hash: "081f4b9c2a7e1d6a0b3c8d9e2f5a1b7c0d3e4f6a8b9c1d2e3f4a5b6c7d8e9", fields: ["Jun Repair Shop", "Tools purchase", "Iloilo", "PHPC 9000"] },
    { id: "CREDIT-DAV-3311", name: "Rosa Sari-sari", primary: "Working capital", region: "Davao", status: "Late", amount: "PHPC 12000", hash: "082f4b9c2a7e1d6a0b3c8d9e2f5a1b7c0d3e4f6a8b9c1d2e3f4a5b6c7d8e9", fields: ["Rosa Sari-sari", "Working capital", "Davao", "PHPC 12000"] }
  ],
  action: { submit: "Create credit request", field1: "Borrower name", field2: "Amount PHPC", field3: "Repayment weeks", success: "Credit request prepared with term hash, schedule preview, and lender escrow route." },
  standards: ["SEP-0041 PHPC loan token transfers", "SEP-0010 borrower/lender authentication", "SEP-0048 loan contract interface", "MPP Channel design for agentic underwriting calls", "CAP-0058 constructor-based role setup"],
  zk: "A ZK credit score proof can show a borrower meets a repayment threshold without revealing every past loan detail.",
  agentic: true
} as const;
