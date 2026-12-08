import {
    Body,
    ClassSerializerInterceptor,
    Controller,
    Delete,
    Get,
    Param,
    Patch,
    Post,
    UnauthorizedException,
    UseInterceptors,
} from '@nestjs/common';
import { BusinessAccessService } from '../../business/services/business.access.service';
import { CommonParamDto } from '../../common/dtos/common.param.dto';
import { OwnershipScope } from '../../common/libraries/ownership.scope';
import { ProcessCommonFind } from '../../common/libraries/process.common.find';
import { AddTransactionCategoryDto } from '../dtos/add.transaction.category.dto';
import { TransactionCategoryFindDto } from '../dtos/transaction.category.find.dto';
import { TransactionCategoryListFilterDto } from '../dtos/transaction.category.list.filter.dto';
import { TransactionCategoryEntity } from '../entities/transaction.category.entity';
import { transactionCategoryFindConfig } from '../libraries/transaction.category.find.config';
import { ProcessTransactionCategoryData } from '../libraries/process.transaction.category.data';
import { ProcessTransactionCategoryList } from '../libraries/process.transaction.category.list';
import { BusinessTransactionCategoryService } from '../services/business.transaction.category.service';

@Controller('business/transaction-categories')
export class BusinessTransactionCategoryController {
    constructor(
        private readonly businessTransactionCategoryService: BusinessTransactionCategoryService,
        private readonly businessAccessService: BusinessAccessService,
    ) {}

    @Post('search')
    async search(@Body() body: TransactionCategoryListFilterDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessTransactionCategoryList(
            OwnershipScope.forBusiness(business),
        ).process(body);
    }

    @Post('find')
    async find(@Body() body: TransactionCategoryFindDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessCommonFind(
            TransactionCategoryEntity,
            transactionCategoryFindConfig(OwnershipScope.forBusiness(business)),
        ).process(body);
    }

    @Post()
    async create(@Body() body: AddTransactionCategoryDto) {
        const business = await this.businessAccessService.validateAccess();

        return new ProcessTransactionCategoryData(
            OwnershipScope.forBusiness(business),
        ).process(body);
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Get(':id')
    async show(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        const record = await TransactionCategoryEntity.first(params.id, {
            relations: [],
        });
        if (!OwnershipScope.forBusiness(business).owns(record))
            throw new UnauthorizedException();

        return record;
    }

    @Patch(':id/activate')
    @UseInterceptors(ClassSerializerInterceptor)
    async activate(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        return this.businessTransactionCategoryService.updateActiveStatus(
            params.id,
            business.id,
            true,
        );
    }

    @Patch(':id/deactivate')
    @UseInterceptors(ClassSerializerInterceptor)
    async deactivate(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        return this.businessTransactionCategoryService.updateActiveStatus(
            params.id,
            business.id,
            false,
        );
    }

    @UseInterceptors(ClassSerializerInterceptor)
    @Delete(':id')
    async remove(@Param() params: CommonParamDto) {
        const business = await this.businessAccessService.validateAccess();

        const record = await TransactionCategoryEntity.first(params.id);
        if (!OwnershipScope.forBusiness(business).owns(record))
            throw new UnauthorizedException();

        return record.softDelete();
    }
}
