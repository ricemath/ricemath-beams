function r = ricemath_beams_call(name, varargin)
    % RICEMATH_BEAMS_CALL  Check the inputs and call the MEX gateway of ricemath.beams.
    %   r = ricemath_beams_call(name, x1, x2, ...)
    %
    %   A plain function on the path (not in a private folder: Octave does not find
    %   private functions of a namespace folder). Inputs must be real numeric arrays;
    %   a logical or integer input is converted to double. Errors: ricemath:beams:argument
    %   for a bad class, ricemath:beams:<kind name> for a C status.
    %
    %   Copyright (c) 2026 Kevin J. Rice
    args = varargin;
    for k = 1:numel(args)
        x = args{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            error('ricemath:beams:argument', 'input %d must be a real numeric array', k);
        end
        if ~isa(x, 'single')
            args{k} = double(x);
        end
    end
    r = ricemath_beams_mex(name, args{:});
end
