export type LoanScheduleInput = {
  principal: number;
  monthlyRatePercent: number;
  weeks: number;
};

export function buildLoanSchedule(input: LoanScheduleInput) {
  const interest = input.principal * (input.monthlyRatePercent / 100) * (input.weeks / 4);
  const totalDue = Math.round(input.principal + interest);
  const weeklyPayment = Math.ceil(totalDue / input.weeks);

  return {
    principal: input.principal,
    interest: Math.round(interest),
    totalDue,
    weeklyPayment,
    installments: input.weeks,
    contractMethod: "create_loan_request",
  };
}
