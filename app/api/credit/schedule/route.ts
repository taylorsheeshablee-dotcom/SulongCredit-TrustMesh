import { NextResponse } from "next/server";
import { buildLoanSchedule } from "@/credit-engine/schedule";

export async function POST(request: Request) {
  const body = await request.json().catch(() => ({}));
  return NextResponse.json({
    status: "scheduled",
    schedule: buildLoanSchedule({
      principal: Number(body.principal || 18000),
      monthlyRatePercent: Number(body.monthlyRatePercent || 4),
      weeks: Number(body.weeks || 12),
    }),
  });
}
