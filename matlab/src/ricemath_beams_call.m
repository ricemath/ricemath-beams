function r = ricemath_beams_call(name, varargin)
    % RICEMATH_BEAMS_CALL  Convert real numeric inputs and call the MEX gateway.
    %   r = ricemath_beams_call(name, inputs...); single selects the _f32 export.
    %   Errors: ricemath:beams:argument or ricemath:beams:<C kind name> with detail.
    %   Copyright (c) 2026 Kevin J. Rice
    for k = 1:numel(varargin)
        x = varargin{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            error('ricemath:beams:argument', 'input %d must be a real numeric array', k);
        end
        if ~isa(x, 'single')
            varargin{k} = double(x);
        end
    end
    r = ricemath_beams_mex(name, varargin{:});
end
